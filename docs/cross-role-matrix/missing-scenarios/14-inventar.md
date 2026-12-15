# Inventar bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-PLACE-002

[CR-PLACE-002](../operations/14-inventar.md#cr-place-002) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Begona tayyorlov ombori.

**When** tayyorlov_masteri#2 begona ombordagi assets ni so‘raydi.

**Then** T2 ga biriktirilmagan ombor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-PLACE-007

[CR-PLACE-007](../operations/14-inventar.md#cr-place-007) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-008

[CR-PLACE-008](../operations/14-inventar.md#cr-place-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-009

[CR-PLACE-009](../operations/14-inventar.md#cr-place-009) · P0 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-010

[CR-PLACE-010](../operations/14-inventar.md#cr-place-010) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-011

[CR-PLACE-011](../operations/14-inventar.md#cr-place-011) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-012

[CR-PLACE-012](../operations/14-inventar.md#cr-place-012) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-013

[CR-PLACE-013](../operations/14-inventar.md#cr-place-013) · P0 · PARTIALLY_COVERED · qolipchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-014

[CR-PLACE-014](../operations/14-inventar.md#cr-place-014) · P0 · PARTIALLY_COVERED · qolipchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-015

[CR-PLACE-015](../operations/14-inventar.md#cr-place-015) · P0 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-016

[CR-PLACE-016](../operations/14-inventar.md#cr-place-016) · P0 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-017

[CR-PLACE-017](../operations/14-inventar.md#cr-place-017) · P0 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-018

[CR-PLACE-018](../operations/14-inventar.md#cr-place-018) · P0 · PARTIALLY_COVERED · brigader#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-019

[CR-PLACE-019](../operations/14-inventar.md#cr-place-019) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-020

[CR-PLACE-020](../operations/14-inventar.md#cr-place-020) · P0 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-021

[CR-PLACE-021](../operations/14-inventar.md#cr-place-021) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-022

[CR-PLACE-022](../operations/14-inventar.md#cr-place-022) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-023

[CR-PLACE-023](../operations/14-inventar.md#cr-place-023) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-024

[CR-PLACE-024](../operations/14-inventar.md#cr-place-024) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-025

[CR-PLACE-025](../operations/14-inventar.md#cr-place-025) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-026

[CR-PLACE-026](../operations/14-inventar.md#cr-place-026) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-027

[CR-PLACE-027](../operations/14-inventar.md#cr-place-027) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** aparatchi#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-028

[CR-PLACE-028](../operations/14-inventar.md#cr-place-028) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-029

[CR-PLACE-029](../operations/14-inventar.md#cr-place-029) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-030

[CR-PLACE-030](../operations/14-inventar.md#cr-place-030) · P0 · NOT_COVERED · material_taminotchi#1 → qolipchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘rtadagi mas’ul state ga qo‘ygan. Oxirgi shaxs qaytarmoqda.

**When** material_taminotchi#1 tanlangan aktivlarni qaytaradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. Barchasi o‘z omborida yoki tranzaksiya to‘liq bekor. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-031

[CR-PLACE-031](../operations/14-inventar.md#cr-place-031) · P0 · NOT_COVERED · qolipchi#1 → material_taminotchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘rtadagi mas’ul state ga qo‘ygan. Oxirgi shaxs qaytarmoqda.

**When** qolipchi#1 tanlangan aktivlarni qaytaradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. Barchasi o‘z omborida yoki tranzaksiya to‘liq bekor. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-032

[CR-PLACE-032](../operations/14-inventar.md#cr-place-032) · P0 · NOT_COVERED · material_taminotchi#1 → admin#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘rtadagi mas’ul state ga qo‘ygan. Oxirgi shaxs qaytarmoqda.

**When** qolipchi#1 tanlangan aktivlarni qaytaradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. Barchasi o‘z omborida yoki tranzaksiya to‘liq bekor. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-033

[CR-PLACE-033](../operations/14-inventar.md#cr-place-033) · P0 · NOT_COVERED · admin#1 → tayyorlov_masteri#1

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-PLACE-034

[CR-PLACE-034](../operations/14-inventar.md#cr-place-034) · P0 · NOT_COVERED · brigader#1 → tayyorlov_masteri#1

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-PLACE-035

[CR-PLACE-035](../operations/14-inventar.md#cr-place-035) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-PLACE-036

[CR-PLACE-036](../operations/14-inventar.md#cr-place-036) · P0 · NOT_COVERED · qolipchi#1 → tayyorlov_masteri#1

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-PLACE-037

[CR-PLACE-037](../operations/14-inventar.md#cr-place-037) · P0 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-PLACE-038

[CR-PLACE-038](../operations/14-inventar.md#cr-place-038) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-039

[CR-PLACE-039](../operations/14-inventar.md#cr-place-039) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-040

[CR-PLACE-040](../operations/14-inventar.md#cr-place-040) · P0 · NOT_COVERED · qolipchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-041

[CR-PLACE-041](../operations/14-inventar.md#cr-place-041) · P0 · NOT_COVERED · aparatchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-042

[CR-PLACE-042](../operations/14-inventar.md#cr-place-042) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-043

[CR-PLACE-043](../operations/14-inventar.md#cr-place-043) · P0 · NOT_COVERED · aparatchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-044

[CR-PLACE-044](../operations/14-inventar.md#cr-place-044) · P0 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-045

[CR-PLACE-045](../operations/14-inventar.md#cr-place-045) · P0 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-046

[CR-PLACE-046](../operations/14-inventar.md#cr-place-046) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-047

[CR-PLACE-047](../operations/14-inventar.md#cr-place-047) · P0 · NOT_COVERED · tayyorlov_masteri#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PLACE-048

[CR-PLACE-048](../operations/14-inventar.md#cr-place-048) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-006

[CR-TRANSREQ-006](../operations/14-inventar.md#cr-transreq-006) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-007

[CR-TRANSREQ-007](../operations/14-inventar.md#cr-transreq-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-008

[CR-TRANSREQ-008](../operations/14-inventar.md#cr-transreq-008) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** tayyorlov_masteri#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-009

[CR-TRANSREQ-009](../operations/14-inventar.md#cr-transreq-009) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-010

[CR-TRANSREQ-010](../operations/14-inventar.md#cr-transreq-010) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** qolipchi#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-011

[CR-TRANSREQ-011](../operations/14-inventar.md#cr-transreq-011) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-012

[CR-TRANSREQ-012](../operations/14-inventar.md#cr-transreq-012) · P0 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-013

[CR-TRANSREQ-013](../operations/14-inventar.md#cr-transreq-013) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-014

[CR-TRANSREQ-014](../operations/14-inventar.md#cr-transreq-014) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-015

[CR-TRANSREQ-015](../operations/14-inventar.md#cr-transreq-015) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-016

[CR-TRANSREQ-016](../operations/14-inventar.md#cr-transreq-016) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-017

[CR-TRANSREQ-017](../operations/14-inventar.md#cr-transreq-017) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-018

[CR-TRANSREQ-018](../operations/14-inventar.md#cr-transreq-018) · P0 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-019

[CR-TRANSREQ-019](../operations/14-inventar.md#cr-transreq-019) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-020

[CR-TRANSREQ-020](../operations/14-inventar.md#cr-transreq-020) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-021

[CR-TRANSREQ-021](../operations/14-inventar.md#cr-transreq-021) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-022

[CR-TRANSREQ-022](../operations/14-inventar.md#cr-transreq-022) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-023

[CR-TRANSREQ-023](../operations/14-inventar.md#cr-transreq-023) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-024

[CR-TRANSREQ-024](../operations/14-inventar.md#cr-transreq-024) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-025

[CR-TRANSREQ-025](../operations/14-inventar.md#cr-transreq-025) · P0 · PARTIALLY_COVERED · qolipchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-026

[CR-TRANSREQ-026](../operations/14-inventar.md#cr-transreq-026) · P0 · PARTIALLY_COVERED · qolipchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-027

[CR-TRANSREQ-027](../operations/14-inventar.md#cr-transreq-027) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-028

[CR-TRANSREQ-028](../operations/14-inventar.md#cr-transreq-028) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-029

[CR-TRANSREQ-029](../operations/14-inventar.md#cr-transreq-029) · P0 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-030

[CR-TRANSREQ-030](../operations/14-inventar.md#cr-transreq-030) · P0 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-031

[CR-TRANSREQ-031](../operations/14-inventar.md#cr-transreq-031) · P0 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-032

[CR-TRANSREQ-032](../operations/14-inventar.md#cr-transreq-032) · P0 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-033

[CR-TRANSREQ-033](../operations/14-inventar.md#cr-transreq-033) · P0 · PARTIALLY_COVERED · brigader#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-034

[CR-TRANSREQ-034](../operations/14-inventar.md#cr-transreq-034) · P0 · PARTIALLY_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-035

[CR-TRANSREQ-035](../operations/14-inventar.md#cr-transreq-035) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Standart rol, inventory vakolati yo‘q.

**When** rezka_master#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Warehouse nomi ma’lumligi transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSREQ-036

[CR-TRANSREQ-036](../operations/14-inventar.md#cr-transreq-036) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Standart rol, inventory vakolati yo‘q.

**When** tayyorlov_ishchisi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Warehouse nomi ma’lumligi transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSREQ-037

[CR-TRANSREQ-037](../operations/14-inventar.md#cr-transreq-037) · P0 · NOT_COVERED · qolipchi#1 → homashyo_rezkachi#1

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Standart rol, inventory vakolati yo‘q.

**When** homashyo_rezkachi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Warehouse nomi ma’lumligi transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSREQ-038

[CR-TRANSREQ-038](../operations/14-inventar.md#cr-transreq-038) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-039

[CR-TRANSREQ-039](../operations/14-inventar.md#cr-transreq-039) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-040

[CR-TRANSREQ-040](../operations/14-inventar.md#cr-transreq-040) · P0 · NOT_COVERED · qolipchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-041

[CR-TRANSREQ-041](../operations/14-inventar.md#cr-transreq-041) · P0 · NOT_COVERED · qolipchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-042

[CR-TRANSREQ-042](../operations/14-inventar.md#cr-transreq-042) · P0 · NOT_COVERED · aparatchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-043

[CR-TRANSREQ-043](../operations/14-inventar.md#cr-transreq-043) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-044

[CR-TRANSREQ-044](../operations/14-inventar.md#cr-transreq-044) · P0 · NOT_COVERED · aparatchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-045

[CR-TRANSREQ-045](../operations/14-inventar.md#cr-transreq-045) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-046

[CR-TRANSREQ-046](../operations/14-inventar.md#cr-transreq-046) · P0 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-047

[CR-TRANSREQ-047](../operations/14-inventar.md#cr-transreq-047) · P0 · NOT_COVERED · tayyorlov_masteri#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSREQ-048

[CR-TRANSREQ-048](../operations/14-inventar.md#cr-transreq-048) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-006

[CR-TRANSIT-006](../operations/14-inventar.md#cr-transit-006) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** material_taminotchi#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-007

[CR-TRANSIT-007](../operations/14-inventar.md#cr-transit-007) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** qolipchi#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-008

[CR-TRANSIT-008](../operations/14-inventar.md#cr-transit-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-009

[CR-TRANSIT-009](../operations/14-inventar.md#cr-transit-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-010

[CR-TRANSIT-010](../operations/14-inventar.md#cr-transit-010) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-011

[CR-TRANSIT-011](../operations/14-inventar.md#cr-transit-011) · P0 · PARTIALLY_COVERED · qolipchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-012

[CR-TRANSIT-012](../operations/14-inventar.md#cr-transit-012) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-013

[CR-TRANSIT-013](../operations/14-inventar.md#cr-transit-013) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-014

[CR-TRANSIT-014](../operations/14-inventar.md#cr-transit-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-015

[CR-TRANSIT-015](../operations/14-inventar.md#cr-transit-015) · P0 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-016

[CR-TRANSIT-016](../operations/14-inventar.md#cr-transit-016) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** aparatchi#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-017

[CR-TRANSIT-017](../operations/14-inventar.md#cr-transit-017) · P0 · NOT_COVERED · admin#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-018

[CR-TRANSIT-018](../operations/14-inventar.md#cr-transit-018) · P0 · NOT_COVERED · brigader#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-019

[CR-TRANSIT-019](../operations/14-inventar.md#cr-transit-019) · P0 · NOT_COVERED · material_taminotchi#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-020

[CR-TRANSIT-020](../operations/14-inventar.md#cr-transit-020) · P0 · NOT_COVERED · material_taminotchi#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-021

[CR-TRANSIT-021](../operations/14-inventar.md#cr-transit-021) · P0 · NOT_COVERED · qolipchi#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-022

[CR-TRANSIT-022](../operations/14-inventar.md#cr-transit-022) · P0 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-023

[CR-TRANSIT-023](../operations/14-inventar.md#cr-transit-023) · P0 · NOT_COVERED · admin#1 → material_taminotchi#1 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-024

[CR-TRANSIT-024](../operations/14-inventar.md#cr-transit-024) · P0 · NOT_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-025

[CR-TRANSIT-025](../operations/14-inventar.md#cr-transit-025) · P0 · NOT_COVERED · admin#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-026

[CR-TRANSIT-026](../operations/14-inventar.md#cr-transit-026) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-027

[CR-TRANSIT-027](../operations/14-inventar.md#cr-transit-027) · P0 · NOT_COVERED · brigader#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-028

[CR-TRANSIT-028](../operations/14-inventar.md#cr-transit-028) · P0 · NOT_COVERED · brigader#1 → brigader#2 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-034

[CR-TRANSIT-034](../operations/14-inventar.md#cr-transit-034) · P0 · NOT_COVERED · material_taminotchi#1 → qolipchi#1 → qolipchi#2 · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** qolipchi#2 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-035

[CR-TRANSIT-035](../operations/14-inventar.md#cr-transit-035) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#3 · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** tayyorlov_masteri#3 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T3 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-036

[CR-TRANSIT-036](../operations/14-inventar.md#cr-transit-036) · P0 · NOT_COVERED · material_taminotchi#1 → qolipchi#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** admin#1 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-037

[CR-TRANSIT-037](../operations/14-inventar.md#cr-transit-037) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** brigader#1 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-038

[CR-TRANSIT-038](../operations/14-inventar.md#cr-transit-038) · P0 · NOT_COVERED · qolipchi#1 → material_taminotchi#1 → qolipchi#1

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tasdiqlangan. Jo‘natilmasdan oldin manba faqat o‘z huquqi bilan receive qilmoqchi.

**When** qolipchi#1 receive yuboradi.

**Then** Maqsad vakolati va InTransit yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSIT-039

[CR-TRANSIT-039](../operations/14-inventar.md#cr-transit-039) · P0 · NOT_COVERED · material_taminotchi#1 → qolipchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tasdiqlangan. Jo‘natilmasdan oldin manba faqat o‘z huquqi bilan receive qilmoqchi.

**When** material_taminotchi#1 receive yuboradi.

**Then** Maqsad vakolati va InTransit yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSIT-040

[CR-TRANSIT-040](../operations/14-inventar.md#cr-transit-040) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tasdiqlangan. Jo‘natilmasdan oldin manba faqat o‘z huquqi bilan receive qilmoqchi.

**When** tayyorlov_masteri#1 receive yuboradi.

**Then** Maqsad vakolati va InTransit yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSIT-041

[CR-TRANSIT-041](../operations/14-inventar.md#cr-transit-041) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Yuboruvchi faqat jo‘natuvchi omborida mas’ul. Ikkinchi assignment yo‘q.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Maqsad tomoni nomidan approve qilolmaydi. Ikkala ombor ham boshqarilsa yaratishning o‘zi boshqa yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSIT-042

[CR-TRANSIT-042](../operations/14-inventar.md#cr-transit-042) · P0 · NOT_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Yuboruvchi faqat jo‘natuvchi omborida mas’ul. Ikkinchi assignment yo‘q.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Maqsad tomoni nomidan approve qilolmaydi. Ikkala ombor ham boshqarilsa yaratishning o‘zi boshqa yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSIT-043

[CR-TRANSIT-043](../operations/14-inventar.md#cr-transit-043) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Yuboruvchi faqat jo‘natuvchi omborida mas’ul. Ikkinchi assignment yo‘q.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Maqsad tomoni nomidan approve qilolmaydi. Ikkala ombor ham boshqarilsa yaratishning o‘zi boshqa yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSIT-044

[CR-TRANSIT-044](../operations/14-inventar.md#cr-transit-044) · P0 · NOT_COVERED · admin#1 → qolipchi#1 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-045

[CR-TRANSIT-045](../operations/14-inventar.md#cr-transit-045) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-046

[CR-TRANSIT-046](../operations/14-inventar.md#cr-transit-046) · P0 · NOT_COVERED · admin#1 → tayyorlov_masteri#1 · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-047

[CR-TRANSIT-047](../operations/14-inventar.md#cr-transit-047) · P0 · NOT_COVERED · brigader#1 → material_taminotchi#1 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-048

[CR-TRANSIT-048](../operations/14-inventar.md#cr-transit-048) · P0 · NOT_COVERED · brigader#1 → qolipchi#1 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-049

[CR-TRANSIT-049](../operations/14-inventar.md#cr-transit-049) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-050

[CR-TRANSIT-050](../operations/14-inventar.md#cr-transit-050) · P0 · NOT_COVERED · qolipchi#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-051

[CR-TRANSIT-051](../operations/14-inventar.md#cr-transit-051) · P0 · NOT_COVERED · aparatchi#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-052

[CR-TRANSIT-052](../operations/14-inventar.md#cr-transit-052) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q32](../open-questions/README.md#q32)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-053

[CR-TRANSIT-053](../operations/14-inventar.md#cr-transit-053) · P0 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q32](../open-questions/README.md#q32)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-054

[CR-TRANSIT-054](../operations/14-inventar.md#cr-transit-054) · P0 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-055

[CR-TRANSIT-055](../operations/14-inventar.md#cr-transit-055) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-056

[CR-TRANSIT-056](../operations/14-inventar.md#cr-transit-056) · P0 · NOT_COVERED · werka#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-057

[CR-TRANSIT-057](../operations/14-inventar.md#cr-transit-057) · P0 · NOT_COVERED · werka#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-058

[CR-TRANSIT-058](../operations/14-inventar.md#cr-transit-058) · P0 · NOT_COVERED · werka#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-059

[CR-TRANSIT-059](../operations/14-inventar.md#cr-transit-059) · P0 · NOT_COVERED · werka#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSIT-060

[CR-TRANSIT-060](../operations/14-inventar.md#cr-transit-060) · P0 · NOT_COVERED · werka#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKEDIT-001

[CR-STOCKEDIT-001](../operations/14-inventar.md#cr-stockedit-001) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Available va tegishli scope, quantity=10.5, INK-WHITE.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** 30AA va GSR-30AA saqlangan. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-002

[CR-STOCKEDIT-002](../operations/14-inventar.md#cr-stockedit-002) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. D xuddi shu stockni PUT qiladi.

**When** admin#1 miqdor yoki materialni tuzatadi.

**Then** HTTP 403. P maxsus roli talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-003

[CR-STOCKEDIT-003](../operations/14-inventar.md#cr-stockedit-003) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. DELETE, admin profil.

**When** admin#1 yashirishni so‘raydi.

**Then** HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-004

[CR-STOCKEDIT-004](../operations/14-inventar.md#cr-stockedit-004) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. O‘z doirasida available qator.

**When** material_taminotchi#1 DELETE yuboradi.

**Then** Barcode 30AA lookupdan yo‘qoladi. PG da status deleted, oldingi receipt va audit bilan. Qayta ishlatish uchun available emas. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-005

[CR-STOCKEDIT-005](../operations/14-inventar.md#cr-stockedit-005) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Boshqa orderga reserved qator.

**When** material_taminotchi#1 PUT yoki DELETE yuboradi.

**Then** PUT va DELETE 409, raw_material_stock_locked. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-006

[CR-STOCKEDIT-006](../operations/14-inventar.md#cr-stockedit-006) · P0 · NOT_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q34](../open-questions/README.md#q34)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#2 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKEDIT-007

[CR-STOCKEDIT-007](../operations/14-inventar.md#cr-stockedit-007) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q34](../open-questions/README.md#q34)

**Given** tayyorlov_masteri#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKEDIT-008

[CR-STOCKEDIT-008](../operations/14-inventar.md#cr-stockedit-008) · P0 · NOT_COVERED · metalayzer#1 → material_taminotchi#1 · [Q34](../open-questions/README.md#q34)

**Given** metalayzer#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKEDIT-009

[CR-STOCKEDIT-009](../operations/14-inventar.md#cr-stockedit-009) · P0 · NOT_COVERED · homashyo_rezkachi#1 → material_taminotchi#1 · [Q34](../open-questions/README.md#q34)

**Given** homashyo_rezkachi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKEDIT-010

[CR-STOCKEDIT-010](../operations/14-inventar.md#cr-stockedit-010) · P0 · NOT_COVERED · material_taminotchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** brigader#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-011

[CR-STOCKEDIT-011](../operations/14-inventar.md#cr-stockedit-011) · P0 · NOT_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** aparatchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-012

[CR-STOCKEDIT-012](../operations/14-inventar.md#cr-stockedit-012) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** tayyorlov_masteri#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-013

[CR-STOCKEDIT-013](../operations/14-inventar.md#cr-stockedit-013) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** rezka_master#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-014

[CR-STOCKEDIT-014](../operations/14-inventar.md#cr-stockedit-014) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. A/R rulonni band qildi yoki ishlatmoqda.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-015

[CR-STOCKEDIT-015](../operations/14-inventar.md#cr-stockedit-015) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → rezka_master#1 → material_taminotchi#2

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. A/R rulonni band qildi yoki ishlatmoqda.

**When** material_taminotchi#2 miqdor yoki materialni tuzatadi.

**Then** Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKEDIT-016

[CR-STOCKEDIT-016](../operations/14-inventar.md#cr-stockedit-016) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. A/R rulonni band qildi yoki ishlatmoqda.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-002

[CR-WHASSIGN-002](../operations/14-inventar.md#cr-whassign-002) · P1 · PARTIALLY_COVERED · admin#1 → werka#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mas’ul ombori yo‘q.

**When** werka#1 tegishli kirish bilan ombor va mas’ullarni qayta o‘qiydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Bo‘sh ro‘yxat, yashirin umumiy ruxsat yo‘q. P va W faqat assignment scope dagi ro‘yxatni ko‘radi. Haqiqiy ombor nomi canonical apparatus ID bilan almashtirilmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** W1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-005

[CR-WHASSIGN-005](../operations/14-inventar.md#cr-whassign-005) · P1 · NOT_COVERED · admin#1 → chiqindi_qabulchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Chiqindi uchun mas’ul va mavjud profil.

**When** admin#1 chiqindi_qabulchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Faqat waste ombor. Oddiy ombor yoki apparat assignment turi emas. C ning faol quti siklidagi qabul yo‘li real warehouse bilan cheklanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-006

[CR-WHASSIGN-006](../operations/14-inventar.md#cr-whassign-006) · P1 · NOT_COVERED · brigader#1 → chiqindi_qabulchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Chiqindi uchun mas’ul va mavjud profil.

**When** brigader#1 chiqindi_qabulchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Faqat waste ombor. Oddiy ombor yoki apparat assignment turi emas. C ning faol quti siklidagi qabul yo‘li real warehouse bilan cheklanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-007

[CR-WHASSIGN-007](../operations/14-inventar.md#cr-whassign-007) · P1 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 qolipchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-008

[CR-WHASSIGN-008](../operations/14-inventar.md#cr-whassign-008) · P1 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 tayyorlov_masteri#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-009

[CR-WHASSIGN-009](../operations/14-inventar.md#cr-whassign-009) · P1 · PARTIALLY_COVERED · admin#1 → homashyo_rezkachi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 homashyo_rezkachi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-010

[CR-WHASSIGN-010](../operations/14-inventar.md#cr-whassign-010) · P1 · PARTIALLY_COVERED · admin#1 → metalayzer#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 metalayzer#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-011

[CR-WHASSIGN-011](../operations/14-inventar.md#cr-whassign-011) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 brigader#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-012

[CR-WHASSIGN-012](../operations/14-inventar.md#cr-whassign-012) · P1 · PARTIALLY_COVERED · admin#1 → werka#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 werka#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-013

[CR-WHASSIGN-013](../operations/14-inventar.md#cr-whassign-013) · P1 · PARTIALLY_COVERED · brigader#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 qolipchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-014

[CR-WHASSIGN-014](../operations/14-inventar.md#cr-whassign-014) · P1 · PARTIALLY_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 tayyorlov_masteri#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-015

[CR-WHASSIGN-015](../operations/14-inventar.md#cr-whassign-015) · P1 · PARTIALLY_COVERED · brigader#1 → homashyo_rezkachi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 homashyo_rezkachi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-016

[CR-WHASSIGN-016](../operations/14-inventar.md#cr-whassign-016) · P1 · PARTIALLY_COVERED · brigader#1 → metalayzer#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 metalayzer#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-017

[CR-WHASSIGN-017](../operations/14-inventar.md#cr-whassign-017) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 brigader#1 ni mas’ul qiladi.

**Then** Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-018

[CR-WHASSIGN-018](../operations/14-inventar.md#cr-whassign-018) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 brigader#2 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-019

[CR-WHASSIGN-019](../operations/14-inventar.md#cr-whassign-019) · P1 · PARTIALLY_COVERED · brigader#1 → werka#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 werka#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-020

[CR-WHASSIGN-020](../operations/14-inventar.md#cr-whassign-020) · P1 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 material_taminotchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-021

[CR-WHASSIGN-021](../operations/14-inventar.md#cr-whassign-021) · P1 · PARTIALLY_COVERED · admin#1 → rezka_master#1

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** admin#1 rezka_master#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-022

[CR-WHASSIGN-022](../operations/14-inventar.md#cr-whassign-022) · P1 · PARTIALLY_COVERED · admin#1 → tayyorlov_ishchisi#1

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** admin#1 tayyorlov_ishchisi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-023

[CR-WHASSIGN-023](../operations/14-inventar.md#cr-whassign-023) · P1 · PARTIALLY_COVERED · admin#1 → boyoqchi#1

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** admin#1 boyoqchi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-024

[CR-WHASSIGN-024](../operations/14-inventar.md#cr-whassign-024) · P1 · PARTIALLY_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** brigader#1 rezka_master#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-025

[CR-WHASSIGN-025](../operations/14-inventar.md#cr-whassign-025) · P1 · PARTIALLY_COVERED · brigader#1 → tayyorlov_ishchisi#1

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** brigader#1 tayyorlov_ishchisi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-026

[CR-WHASSIGN-026](../operations/14-inventar.md#cr-whassign-026) · P1 · PARTIALLY_COVERED · brigader#1 → boyoqchi#1

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** brigader#1 boyoqchi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-029

[CR-WHASSIGN-029](../operations/14-inventar.md#cr-whassign-029) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** brigader#1 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-030

[CR-WHASSIGN-030](../operations/14-inventar.md#cr-whassign-030) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** admin#1 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-031

[CR-WHASSIGN-031](../operations/14-inventar.md#cr-whassign-031) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** admin#2 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D2 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-032

[CR-WHASSIGN-032](../operations/14-inventar.md#cr-whassign-032) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** brigader#2 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G2 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WHASSIGN-033

[CR-WHASSIGN-033](../operations/14-inventar.md#cr-whassign-033) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1 → material_taminotchi#1

**Given** material_taminotchi#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** material_taminotchi#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-034

[CR-WHASSIGN-034](../operations/14-inventar.md#cr-whassign-034) · P1 · PARTIALLY_COVERED · qolipchi#1 → brigader#1 → qolipchi#1

**Given** qolipchi#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** qolipchi#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-035

[CR-WHASSIGN-035](../operations/14-inventar.md#cr-whassign-035) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** tayyorlov_masteri#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-036

[CR-WHASSIGN-036](../operations/14-inventar.md#cr-whassign-036) · P1 · PARTIALLY_COVERED · werka#1 → admin#1 → werka#1

**Given** werka#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** werka#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-WHASSIGN-037

[CR-WHASSIGN-037](../operations/14-inventar.md#cr-whassign-037) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. G1 A1 ga ombor tayinlaydi. A1 darajasi Brigader va login faol.

**When** brigader#1 aparatchi#1 ni omborga mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — G ning manager doirasi, ombor turi va A ning haqiqiy darajasi tekshiriladi. P va W faqat assignment scope dagi ro‘yxatni ko‘radi. Haqiqiy ombor nomi canonical apparatus ID bilan almashtirilmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-002

[CR-TRANSVOID-002](../operations/14-inventar.md#cr-transvoid-002) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-003

[CR-TRANSVOID-003](../operations/14-inventar.md#cr-transvoid-003) · P1 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-004

[CR-TRANSVOID-004](../operations/14-inventar.md#cr-transvoid-004) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** tayyorlov_masteri#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-005

[CR-TRANSVOID-005](../operations/14-inventar.md#cr-transvoid-005) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-006

[CR-TRANSVOID-006](../operations/14-inventar.md#cr-transvoid-006) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** qolipchi#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-007

[CR-TRANSVOID-007](../operations/14-inventar.md#cr-transvoid-007) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-008

[CR-TRANSVOID-008](../operations/14-inventar.md#cr-transvoid-008) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-009

[CR-TRANSVOID-009](../operations/14-inventar.md#cr-transvoid-009) · P1 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-010

[CR-TRANSVOID-010](../operations/14-inventar.md#cr-transvoid-010) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-011

[CR-TRANSVOID-011](../operations/14-inventar.md#cr-transvoid-011) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** material_taminotchi#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-012

[CR-TRANSVOID-012](../operations/14-inventar.md#cr-transvoid-012) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** qolipchi#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-013

[CR-TRANSVOID-013](../operations/14-inventar.md#cr-transvoid-013) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** tayyorlov_masteri#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-014

[CR-TRANSVOID-014](../operations/14-inventar.md#cr-transvoid-014) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** aparatchi#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-015

[CR-TRANSVOID-015](../operations/14-inventar.md#cr-transvoid-015) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** material_taminotchi#1 manba tomonidan cancel yuboradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-016

[CR-TRANSVOID-016](../operations/14-inventar.md#cr-transvoid-016) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** tayyorlov_masteri#1 manba tomonidan cancel yuboradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-017

[CR-TRANSVOID-017](../operations/14-inventar.md#cr-transvoid-017) · P1 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** qolipchi#1 manba tomonidan cancel yuboradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-018

[CR-TRANSVOID-018](../operations/14-inventar.md#cr-transvoid-018) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. InTransit yoki Received.

**When** material_taminotchi#1 cancel yuboradi.

**Then** Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSVOID-019

[CR-TRANSVOID-019](../operations/14-inventar.md#cr-transvoid-019) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. InTransit yoki Received.

**When** tayyorlov_masteri#1 cancel yuboradi.

**Then** Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSVOID-020

[CR-TRANSVOID-020](../operations/14-inventar.md#cr-transvoid-020) · P1 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1 → qolipchi#1

**Given** qolipchi#1 dan rezerv bilan transfer bor. InTransit yoki Received.

**When** qolipchi#1 cancel yuboradi.

**Then** Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSVOID-021

[CR-TRANSVOID-021](../operations/14-inventar.md#cr-transvoid-021) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 → admin#1

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Avval qo‘llangan idempotency key boshqa transfer yoki boshqa action ga berildi.

**When** admin#1 transferni rad qiladi.

**Then** Ruxsatli actor bo‘lsa ham key conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSVOID-022

[CR-TRANSVOID-022](../operations/14-inventar.md#cr-transvoid-022) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 dan rezerv bilan transfer bor. Avval qo‘llangan idempotency key boshqa transfer yoki boshqa action ga berildi.

**When** brigader#1 transferni rad qiladi.

**Then** Ruxsatli actor bo‘lsa ham key conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSVOID-023

[CR-TRANSVOID-023](../operations/14-inventar.md#cr-transvoid-023) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Avval qo‘llangan idempotency key boshqa transfer yoki boshqa action ga berildi.

**When** material_taminotchi#2 transferni rad qiladi.

**Then** Ruxsatli actor bo‘lsa ham key conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-TRANSVOID-024

[CR-TRANSVOID-024](../operations/14-inventar.md#cr-transvoid-024) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-025

[CR-TRANSVOID-025](../operations/14-inventar.md#cr-transvoid-025) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-026

[CR-TRANSVOID-026](../operations/14-inventar.md#cr-transvoid-026) · P1 · NOT_COVERED · admin#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-027

[CR-TRANSVOID-027](../operations/14-inventar.md#cr-transvoid-027) · P1 · NOT_COVERED · admin#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-028

[CR-TRANSVOID-028](../operations/14-inventar.md#cr-transvoid-028) · P1 · NOT_COVERED · admin#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-029

[CR-TRANSVOID-029](../operations/14-inventar.md#cr-transvoid-029) · P1 · NOT_COVERED · admin#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-030

[CR-TRANSVOID-030](../operations/14-inventar.md#cr-transvoid-030) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-031

[CR-TRANSVOID-031](../operations/14-inventar.md#cr-transvoid-031) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-032

[CR-TRANSVOID-032](../operations/14-inventar.md#cr-transvoid-032) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-033

[CR-TRANSVOID-033](../operations/14-inventar.md#cr-transvoid-033) · P1 · NOT_COVERED · brigader#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-034

[CR-TRANSVOID-034](../operations/14-inventar.md#cr-transvoid-034) · P1 · NOT_COVERED · brigader#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-035

[CR-TRANSVOID-035](../operations/14-inventar.md#cr-transvoid-035) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-036

[CR-TRANSVOID-036](../operations/14-inventar.md#cr-transvoid-036) · P1 · NOT_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-037

[CR-TRANSVOID-037](../operations/14-inventar.md#cr-transvoid-037) · P1 · NOT_COVERED · material_taminotchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-038

[CR-TRANSVOID-038](../operations/14-inventar.md#cr-transvoid-038) · P1 · NOT_COVERED · material_taminotchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-039

[CR-TRANSVOID-039](../operations/14-inventar.md#cr-transvoid-039) · P1 · NOT_COVERED · qolipchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-040

[CR-TRANSVOID-040](../operations/14-inventar.md#cr-transvoid-040) · P1 · NOT_COVERED · qolipchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-041

[CR-TRANSVOID-041](../operations/14-inventar.md#cr-transvoid-041) · P1 · NOT_COVERED · qolipchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-042

[CR-TRANSVOID-042](../operations/14-inventar.md#cr-transvoid-042) · P1 · NOT_COVERED · qolipchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-043

[CR-TRANSVOID-043](../operations/14-inventar.md#cr-transvoid-043) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-044

[CR-TRANSVOID-044](../operations/14-inventar.md#cr-transvoid-044) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-045

[CR-TRANSVOID-045](../operations/14-inventar.md#cr-transvoid-045) · P1 · NOT_COVERED · aparatchi#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-046

[CR-TRANSVOID-046](../operations/14-inventar.md#cr-transvoid-046) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-047

[CR-TRANSVOID-047](../operations/14-inventar.md#cr-transvoid-047) · P1 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-048

[CR-TRANSVOID-048](../operations/14-inventar.md#cr-transvoid-048) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-049

[CR-TRANSVOID-049](../operations/14-inventar.md#cr-transvoid-049) · P1 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-050

[CR-TRANSVOID-050](../operations/14-inventar.md#cr-transvoid-050) · P1 · NOT_COVERED · tayyorlov_masteri#1 → qolipchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-051

[CR-TRANSVOID-051](../operations/14-inventar.md#cr-transvoid-051) · P1 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-052

[CR-TRANSVOID-052](../operations/14-inventar.md#cr-transvoid-052) · P1 · NOT_COVERED · werka#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-053

[CR-TRANSVOID-053](../operations/14-inventar.md#cr-transvoid-053) · P1 · NOT_COVERED · werka#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-054

[CR-TRANSVOID-054](../operations/14-inventar.md#cr-transvoid-054) · P1 · NOT_COVERED · werka#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-055

[CR-TRANSVOID-055](../operations/14-inventar.md#cr-transvoid-055) · P1 · NOT_COVERED · werka#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSVOID-056

[CR-TRANSVOID-056](../operations/14-inventar.md#cr-transvoid-056) · P1 · NOT_COVERED · werka#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-001

[CR-STOCK-001](../operations/14-inventar.md#cr-stock-001) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. O‘z ombori va guruhiga tegishli rulon.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Assignment uchun mavjud stock ko‘rinadi. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCK-002

[CR-STOCK-002](../operations/14-inventar.md#cr-stock-002) · P1 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-003

[CR-STOCK-003](../operations/14-inventar.md#cr-stock-003) · P1 · PARTIALLY_COVERED · rezka_master#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** rezka_master#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-004

[CR-STOCK-004](../operations/14-inventar.md#cr-stock-004) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#2 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-005

[CR-STOCK-005](../operations/14-inventar.md#cr-stock-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-006

[CR-STOCK-006](../operations/14-inventar.md#cr-stock-006) · P1 · PARTIALLY_COVERED · homashyo_rezkachi#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** homashyo_rezkachi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-007

[CR-STOCK-007](../operations/14-inventar.md#cr-stock-007) · P1 · PARTIALLY_COVERED · metalayzer#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** metalayzer#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-008

[CR-STOCK-008](../operations/14-inventar.md#cr-stock-008) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** admin#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-009

[CR-STOCK-009](../operations/14-inventar.md#cr-stock-009) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** brigader#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-010

[CR-STOCK-010](../operations/14-inventar.md#cr-stock-010) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** aparatchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-011

[CR-STOCK-011](../operations/14-inventar.md#cr-stock-011) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Lookup so‘rovida apparatus va barcode berilgan.

**When** aparatchi#1 assignment lookup so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Nomzod order band qilish yoki ishga tushirish huquqini bermaydi. Mos order va mavjud bog‘lanish o‘qiladi. Yangi reservation yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-012

[CR-STOCK-012](../operations/14-inventar.md#cr-stock-012) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 kirimi yoki ishlatgan barcode tizimda bor. Lookup so‘rovida apparatus va barcode berilgan.

**When** aparatchi#1 assignment lookup so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Nomzod order band qilish yoki ishga tushirish huquqini bermaydi. Mos order va mavjud bog‘lanish o‘qiladi. Yangi reservation yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-013

[CR-STOCK-013](../operations/14-inventar.md#cr-stock-013) · P1 · NOT_COVERED · werka#1 → material_taminotchi#1 · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** material_taminotchi#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-014

[CR-STOCK-014](../operations/14-inventar.md#cr-stock-014) · P1 · NOT_COVERED · werka#1 → qolipchi#1 · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** qolipchi#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-015

[CR-STOCK-015](../operations/14-inventar.md#cr-stock-015) · P1 · NOT_COVERED · werka#1 → tayyorlov_masteri#1 · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** tayyorlov_masteri#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-016

[CR-STOCK-016](../operations/14-inventar.md#cr-stock-016) · P1 · NOT_COVERED · werka#1 → aparatchi#1 · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** aparatchi#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCK-017

[CR-STOCK-017](../operations/14-inventar.md#cr-stock-017) · P1 · NOT_COVERED · werka#1 → brigader#1 · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** brigader#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-005

[CR-STOCKPRINT-005](../operations/14-inventar.md#cr-stockprint-005) · P1 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKPRINT-006

[CR-STOCKPRINT-006](../operations/14-inventar.md#cr-stockprint-006) · P1 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKPRINT-007

[CR-STOCKPRINT-007](../operations/14-inventar.md#cr-stockprint-007) · P1 · PARTIALLY_COVERED · admin#1 → werka#1

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKPRINT-008

[CR-STOCKPRINT-008](../operations/14-inventar.md#cr-stockprint-008) · P1 · PARTIALLY_COVERED · admin#1 → qolipchi#1

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

### CR-STOCKPRINT-009

[CR-STOCKPRINT-009](../operations/14-inventar.md#cr-stockprint-009) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-010

[CR-STOCKPRINT-010](../operations/14-inventar.md#cr-stockprint-010) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** tayyorlov_masteri#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-011

[CR-STOCKPRINT-011](../operations/14-inventar.md#cr-stockprint-011) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-012

[CR-STOCKPRINT-012](../operations/14-inventar.md#cr-stockprint-012) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-013

[CR-STOCKPRINT-013](../operations/14-inventar.md#cr-stockprint-013) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** material_taminotchi#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-014

[CR-STOCKPRINT-014](../operations/14-inventar.md#cr-stockprint-014) · P1 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1 · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-015

[CR-STOCKPRINT-015](../operations/14-inventar.md#cr-stockprint-015) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1 · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-016

[CR-STOCKPRINT-016](../operations/14-inventar.md#cr-stockprint-016) · P1 · NOT_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** material_taminotchi#2 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-017

[CR-STOCKPRINT-017](../operations/14-inventar.md#cr-stockprint-017) · P1 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** material_taminotchi#1 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-018

[CR-STOCKPRINT-018](../operations/14-inventar.md#cr-stockprint-018) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q35](../open-questions/README.md#q35)

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** brigader#1 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-019

[CR-STOCKPRINT-019](../operations/14-inventar.md#cr-stockprint-019) · P1 · NOT_COVERED · material_taminotchi#1 → admin#1 · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** admin#1 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-020

[CR-STOCKPRINT-020](../operations/14-inventar.md#cr-stockprint-020) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q51](../open-questions/README.md#q51)

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Xomashyo birinchi actor bilan bog‘langan. Yangi so‘rovchi manager.

**When** admin#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Mavjud EPC qayta ishlatiladi. Avvalgi prepare tokenini boshqa shaxs sifatida yuborish alohida savol. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-021

[CR-STOCKPRINT-021](../operations/14-inventar.md#cr-stockprint-021) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Xomashyo birinchi actor bilan bog‘langan. Yangi so‘rovchi manager.

**When** admin#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Mavjud EPC qayta ishlatiladi. Avvalgi prepare tokenini boshqa shaxs sifatida yuborish alohida savol. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-022

[CR-STOCKPRINT-022](../operations/14-inventar.md#cr-stockprint-022) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-023

[CR-STOCKPRINT-023](../operations/14-inventar.md#cr-stockprint-023) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-024

[CR-STOCKPRINT-024](../operations/14-inventar.md#cr-stockprint-024) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q35](../open-questions/README.md#q35)

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-025

[CR-STOCKPRINT-025](../operations/14-inventar.md#cr-stockprint-025) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** admin#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-026

[CR-STOCKPRINT-026](../operations/14-inventar.md#cr-stockprint-026) · P1 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-027

[CR-STOCKPRINT-027](../operations/14-inventar.md#cr-stockprint-027) · P1 · NOT_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-028

[CR-STOCKPRINT-028](../operations/14-inventar.md#cr-stockprint-028) · P1 · NOT_COVERED · brigader#1 → qolipchi#1 · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-029

[CR-STOCKPRINT-029](../operations/14-inventar.md#cr-stockprint-029) · P1 · NOT_COVERED · brigader#1 → werka#1 · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-030

[CR-STOCKPRINT-030](../operations/14-inventar.md#cr-stockprint-030) · P1 · NOT_COVERED · material_taminotchi#1 → qolipchi#1 · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-031

[CR-STOCKPRINT-031](../operations/14-inventar.md#cr-stockprint-031) · P1 · NOT_COVERED · material_taminotchi#1 → werka#1 · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-032

[CR-STOCKPRINT-032](../operations/14-inventar.md#cr-stockprint-032) · P1 · NOT_COVERED · tayyorlov_masteri#1 → werka#1 · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-STOCKPRINT-033

[CR-STOCKPRINT-033](../operations/14-inventar.md#cr-stockprint-033) · P1 · NOT_COVERED · tayyorlov_masteri#1 → qolipchi#1 · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
