# Qolip bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-TOOLSTART-007

[CR-TOOLSTART-007](../operations/11-qolip.md#cr-toolstart-007) · P0 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 checkout yaratgan yoki catalog-only.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Open fizik berish mavjud bo‘lsa ushlovchi A1 bo‘lishi kerak. Catalog-only uchun soxta berish yaratilmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-008

[CR-TOOLSTART-008](../operations/11-qolip.md#cr-toolstart-008) · P0 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1 → aparatchi#2

**Given** qolipchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 A1 ga berdi, A2 ning skani ham shu kod.

**When** aparatchi#2 tasdiq bilan Start qiladi.

**Then** To‘plam yo‘q yoki boshqa egada. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTART-009

[CR-TOOLSTART-009](../operations/11-qolip.md#cr-toolstart-009) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1 → aparatchi#2

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 A1 ga berdi, A2 ning skani ham shu kod.

**When** aparatchi#2 tasdiq bilan Start qiladi.

**Then** To‘plam yo‘q yoki boshqa egada. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTART-010

[CR-TOOLSTART-010](../operations/11-qolip.md#cr-toolstart-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1 → aparatchi#1

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 tekshiruvdan so‘ng qolipni qayta ishlashga yubordi.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Butun mahsulot bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTART-011

[CR-TOOLSTART-011](../operations/11-qolip.md#cr-toolstart-011) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Queue commit ishlamadi.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Checkout qoldig‘i o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTART-012

[CR-TOOLSTART-012](../operations/11-qolip.md#cr-toolstart-012) · P0 · PARTIALLY_COVERED · admin#1 → qolipchi#1

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Sozlamani o‘zgartirish, standart rol.

**When** qolipchi#1 automatic_confirmation_enabled ni PUT qiladi.

**Then** AdminAccess talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTART-013

[CR-TOOLSTART-013](../operations/11-qolip.md#cr-toolstart-013) · P0 · PARTIALLY_COVERED · admin#1 → aparatchi#1

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Sozlamani o‘zgartirish, standart rol.

**When** aparatchi#1 automatic_confirmation_enabled ni PUT qiladi.

**Then** AdminAccess talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTART-014

[CR-TOOLSTART-014](../operations/11-qolip.md#cr-toolstart-014) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** admin#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-015

[CR-TOOLSTART-015](../operations/11-qolip.md#cr-toolstart-015) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** admin#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-016

[CR-TOOLSTART-016](../operations/11-qolip.md#cr-toolstart-016) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** brigader#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-017

[CR-TOOLSTART-017](../operations/11-qolip.md#cr-toolstart-017) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** brigader#2 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-018

[CR-TOOLSTART-018](../operations/11-qolip.md#cr-toolstart-018) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** brigader#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-019

[CR-TOOLSTART-019](../operations/11-qolip.md#cr-toolstart-019) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** admin#2 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-020

[CR-TOOLSTART-020](../operations/11-qolip.md#cr-toolstart-020) · P0 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Biriktirilgan real Bosma apparati va fizik qolip tanlangan.

**When** admin#1 tasdiq bilan Start qiladi.

**Then** Boshqaruv vakolati operatorning apparat doirasi, apparat turi yoki to‘liq set talabini chetlab o‘tmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-021

[CR-TOOLSTART-021](../operations/11-qolip.md#cr-toolstart-021) · P0 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Biriktirilgan real Bosma apparati va fizik qolip tanlangan.

**When** brigader#1 tasdiq bilan Start qiladi.

**Then** Boshqaruv vakolati operatorning apparat doirasi, apparat turi yoki to‘liq set talabini chetlab o‘tmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTART-022

[CR-TOOLSTART-022](../operations/11-qolip.md#cr-toolstart-022) · P0 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Biriktirilgan real Bosma apparati va fizik qolip tanlangan.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Boshqaruv vakolati operatorning apparat doirasi, apparat turi yoki to‘liq set talabini chetlab o‘tmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-001

[CR-TOOLBACK-001](../operations/11-qolip.md#cr-toolback-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Bosma in_progress yoki print_preflight.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Ish bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-002

[CR-TOOLBACK-002](../operations/11-qolip.md#cr-toolback-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Bosma in_progress yoki print_preflight.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Ish bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-003

[CR-TOOLBACK-003](../operations/11-qolip.md#cr-toolback-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Pauzada yoki roll_detached, navbatda birinchi va muzlamagan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Queue head qolipni saqlaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-004

[CR-TOOLBACK-004](../operations/11-qolip.md#cr-toolback-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Pauzada yoki roll_detached, navbatda birinchi va muzlamagan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Queue head qolipni saqlaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-005

[CR-TOOLBACK-005](../operations/11-qolip.md#cr-toolback-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Frozen yoki completed, yoki pauzada bo‘lib boshdan tushgan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Boshqa aktiv holder bo‘lmasin. Tanlangan katak va warehouse yaroqli bo‘lishi kerak. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-006

[CR-TOOLBACK-006](../operations/11-qolip.md#cr-toolback-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Frozen yoki completed, yoki pauzada bo‘lib boshdan tushgan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Boshqa aktiv holder bo‘lmasin. Tanlangan katak va warehouse yaroqli bo‘lishi kerak. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-008

[CR-TOOLBACK-008](../operations/11-qolip.md#cr-toolback-008) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-009

[CR-TOOLBACK-009](../operations/11-qolip.md#cr-toolback-009) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** qolipchi#2 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-010

[CR-TOOLBACK-010](../operations/11-qolip.md#cr-toolback-010) · P0 · PARTIALLY_COVERED · qolipchi#1 → admin#1

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-011

[CR-TOOLBACK-011](../operations/11-qolip.md#cr-toolback-011) · P0 · PARTIALLY_COVERED · admin#1 → qolipchi#1

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-012

[CR-TOOLBACK-012](../operations/11-qolip.md#cr-toolback-012) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** admin#2 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-013

[CR-TOOLBACK-013](../operations/11-qolip.md#cr-toolback-013) · P0 · NOT_COVERED · qolipchi#1 → brigader#1

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Physical return endpointi, admin workspace GET bilan cheklangan G yoki A.

**When** brigader#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-014

[CR-TOOLBACK-014](../operations/11-qolip.md#cr-toolback-014) · P0 · NOT_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Physical return endpointi, admin workspace GET bilan cheklangan G yoki A.

**When** aparatchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-017

[CR-TOOLBACK-017](../operations/11-qolip.md#cr-toolback-017) · P0 · NOT_COVERED · aparatchi#1 → qolipchi#1 → aparatchi#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. O‘rtadagi shaxs qaytardi. Birinchi ishchi qaytib keldi.

**When** aparatchi#1 eski to‘plamni qayta olib Resume qiladi.

**Then** Eski snapshotdagi barcha code, size, color, set va extension mosligi tekshiriladi. To‘liq egallash yoki rollback. Boshqa ishga berilgan bir kod ham bloklaydi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-018

[CR-TOOLBACK-018](../operations/11-qolip.md#cr-toolback-018) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. O‘rtadagi shaxs qaytardi. Birinchi ishchi qaytib keldi.

**When** aparatchi#1 eski to‘plamni qayta olib Resume qiladi.

**Then** Eski snapshotdagi barcha code, size, color, set va extension mosligi tekshiriladi. To‘liq egallash yoki rollback. Boshqa ishga berilgan bir kod ham bloklaydi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-019

[CR-TOOLBACK-019](../operations/11-qolip.md#cr-toolback-019) · P0 · NOT_COVERED · aparatchi#1 → qolipchi#1 → aparatchi#2 · [Q26](../open-questions/README.md#q26)

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. A1 dan keyin fizik qaytarilgan va A2 ga topshirish rejalangan.

**When** aparatchi#2 Resume ni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q26). Tekshiriladigan kod natijasi — Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. Joriy session.worker_ref va physical issued_to mos bo‘lsa qayta lock, aks holda eski paused holat qoladi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-020

[CR-TOOLBACK-020](../operations/11-qolip.md#cr-toolback-020) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q26](../open-questions/README.md#q26)

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. A1 dan keyin fizik qaytarilgan va A2 ga topshirish rejalangan.

**When** aparatchi#2 Resume ni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q26). Tekshiriladigan kod natijasi — Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. Joriy session.worker_ref va physical issued_to mos bo‘lsa qayta lock, aks holda eski paused holat qoladi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-021

[CR-TOOLBACK-021](../operations/11-qolip.md#cr-toolback-021) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q26](../open-questions/README.md#q26)

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. A1 dan keyin fizik qaytarilgan va A2 ga topshirish rejalangan.

**When** aparatchi#2 Resume ni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q26). Tekshiriladigan kod natijasi — Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. Joriy session.worker_ref va physical issued_to mos bo‘lsa qayta lock, aks holda eski paused holat qoladi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLBACK-022

[CR-TOOLBACK-022](../operations/11-qolip.md#cr-toolback-022) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qayta olish talab qilingan. A2 fizik checkoutni saqlab turibdi.

**When** aparatchi#1 o‘z nomidan eski skan bilan davom ettiradi.

**Then** A1 egalikni chetlab o‘tolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-023

[CR-TOOLBACK-023](../operations/11-qolip.md#cr-toolback-023) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Keyingi bosqich Laminatsiya. Bosma fizik lock saqlanmoqda.

**When** aparatchi#2 tegishli WIP dan Laminatsiyani boshlaydi.

**Then** Laminatsiya tarixiy to‘plamni qayta egallamaydi. WIP lineage davom etadi. Print lock boshqa jarayon tomonidan o‘zgartirilmaydi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLBACK-024

[CR-TOOLBACK-024](../operations/11-qolip.md#cr-toolback-024) · P0 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Fizik qolip operator nomiga biriktirilgan.

**When** aparatchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Checkoutni kim ochgani, egasi va qaytarish vakolati alohida. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-005

[CR-REWORK-005](../operations/11-qolip.md#cr-rework-005) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** qolipchi#2 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-006

[CR-REWORK-006](../operations/11-qolip.md#cr-rework-006) · P0 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** qolipchi#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-007

[CR-REWORK-007](../operations/11-qolip.md#cr-rework-007) · P0 · PARTIALLY_COVERED · qolipchi#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** admin#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-008

[CR-REWORK-008](../operations/11-qolip.md#cr-rework-008) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** admin#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-009

[CR-REWORK-009](../operations/11-qolip.md#cr-rework-009) · P0 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** admin#2 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-010

[CR-REWORK-010](../operations/11-qolip.md#cr-rework-010) · P0 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bitta kod tashqarida, mahsulot umumiy setga ulangan. Q1 umumiy Q-A qolipini reworkga yuborgan. Tanlangan mahsulot ITEM-A. ALT-A boshqa to‘liq to‘plamda bor.

**When** A1 ITEM-A uchun yangi bosma Startni so‘raydi.

**Then** QolipInRework sabab Start rad. Ish, checkout va metraj yaratilmaydi. Ikkala mahsulot uchun umumiy qolip talabi saqlanadi. Q-A ni qaytarib, har ikkala mahsulot bo‘yicha tayyorlikni qayta o‘qing.

**Amal ijrochisi** A1 · **Avval** Q-A reworkda · **Keyin** qolip hali reworkda.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-REWORK-011

[CR-REWORK-011](../operations/11-qolip.md#cr-rework-011) · P0 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#2

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bitta kod tashqarida, mahsulot umumiy setga ulangan. Q1 umumiy Q-A qolipini reworkga yuborgan. Tanlangan mahsulot ITEM-B. ALT-A boshqa to‘liq to‘plamda bor.

**When** A2 ITEM-B uchun yangi bosma Startni so‘raydi.

**Then** QolipInRework sabab Start rad. Ish, checkout va metraj yaratilmaydi. Ikkala mahsulot uchun umumiy qolip talabi saqlanadi. Q-A ni qaytarib, har ikkala mahsulot bo‘yicha tayyorlikni qayta o‘qing.

**Amal ijrochisi** A2 · **Avval** Q-A reworkda · **Keyin** qolip hali reworkda.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-REWORK-012

[CR-REWORK-012](../operations/11-qolip.md#cr-rework-012) · P0 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 → aparatchi#1

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bitta kod tashqarida, mahsulot umumiy setga ulangan.

**When** aparatchi#1 mahsulotda Start qilmoqchi.

**Then** Butun muqobil to‘plam ham qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-REWORK-013

[CR-REWORK-013](../operations/11-qolip.md#cr-rework-013) · P0 · NOT_COVERED · qolipchi#1 → aparatchi#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Barchasi qaytdi. A1 bosma batch chiqardi.

**When** qolipchi#1 yangi metrajni o‘qiydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Faqat birinchi haqiqiy ishlab chiqarish hissasi. O‘quv, takror va keyingi WIP harakati yangi hissa bermaydi. batch va code bilan yagona hissa. Keyingi meter tuzatishi tegishli siklga farq bo‘yicha yoziladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REWORK-014

[CR-REWORK-014](../operations/11-qolip.md#cr-rework-014) · P0 · NOT_COVERED · qolipchi#1 → aparatchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Barchasi qaytdi. A1 bosma batch chiqardi.

**When** qolipchi#2 yangi metrajni o‘qiydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Faqat birinchi haqiqiy ishlab chiqarish hissasi. O‘quv, takror va keyingi WIP harakati yangi hissa bermaydi. batch va code bilan yagona hissa. Keyingi meter tuzatishi tegishli siklga farq bo‘yicha yoziladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-003

[CR-ISSUE-003](../operations/11-qolip.md#cr-issue-003) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** admin#2 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-004

[CR-ISSUE-004](../operations/11-qolip.md#cr-issue-004) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** qolipchi#1 worker_id bilan checkout yaratadi.

**Then** Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-005

[CR-ISSUE-005](../operations/11-qolip.md#cr-issue-005) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** qolipchi#2 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-006

[CR-ISSUE-006](../operations/11-qolip.md#cr-issue-006) · P1 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** qolipchi#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-007

[CR-ISSUE-007](../operations/11-qolip.md#cr-issue-007) · P1 · PARTIALLY_COVERED · qolipchi#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** admin#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-008

[CR-ISSUE-008](../operations/11-qolip.md#cr-issue-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** aparatchi#1 fizik qolip va katak jarayoniga kirgan. A tanlangan ishchi. Vosita bo‘sh, joriy warehouse mos.

**When** qolipchi#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Kimga berilishi va kim berishi alohida. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-009

[CR-ISSUE-009](../operations/11-qolip.md#cr-issue-009) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** aparatchi#1 fizik qolip va katak jarayoniga kirgan. A tanlangan ishchi. Vosita bo‘sh, joriy warehouse mos.

**When** admin#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Kimga berilishi va kim berishi alohida. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ISSUE-010

[CR-ISSUE-010](../operations/11-qolip.md#cr-issue-010) · P1 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. A1 ga berilgan checkout shu mahsulot uchun.

**When** aparatchi#1 checkout bilan order boshlashga tayyorlikni tekshiradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Ikkinchi marta katakdan chiqarish talab qilinmaydi. Eski open checkout tan olinadi. Asl issued_by saqlanadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-ISSUE-011

[CR-ISSUE-011](../operations/11-qolip.md#cr-issue-011) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. A1 ga berilgan checkout shu mahsulot uchun.

**When** aparatchi#1 checkout bilan order boshlashga tayyorlikni tekshiradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Ikkinchi marta katakdan chiqarish talab qilinmaydi. Eski open checkout tan olinadi. Asl issued_by saqlanadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-ISSUE-012

[CR-ISSUE-012](../operations/11-qolip.md#cr-issue-012) · P1 · NOT_COVERED · qolipchi#1 → brigader#1

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. To‘g‘ridan-to‘g‘ri checkout POST.

**When** brigader#1 worker_id bilan checkout yaratadi.

**Then** Ko‘rish yoki ishlab chiqarish vakolati berish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-ISSUE-013

[CR-ISSUE-013](../operations/11-qolip.md#cr-issue-013) · P1 · NOT_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. To‘g‘ridan-to‘g‘ri checkout POST.

**When** aparatchi#1 worker_id bilan checkout yaratadi.

**Then** Ko‘rish yoki ishlab chiqarish vakolati berish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-ISSUE-014

[CR-ISSUE-014](../operations/11-qolip.md#cr-issue-014) · P1 · NOT_COVERED · qolipchi#1 → rezka_master#1

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. To‘g‘ridan-to‘g‘ri checkout POST.

**When** rezka_master#1 worker_id bilan checkout yaratadi.

**Then** Ko‘rish yoki ishlab chiqarish vakolati berish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-ISSUE-015

[CR-ISSUE-015](../operations/11-qolip.md#cr-issue-015) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Begona blok.

**When** qolipchi#2 begona blok uchun cell-qr so‘raydi.

**Then** Q2 ga tayinlanmagan katak QR ini yaratish mumkin emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-001

[CR-TOOLSET-001](../operations/11-qolip.md#cr-toolset-001) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Maqsad ham ruxsatli va qolip band emas.

**When** qolipchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Mos tarkib va aktual joy bo‘yicha qayta tekshiriladi. QR va fizik qoldiq saqlanadi. Mahsulot aloqasi va transfer tarixi bir tranzaksiyada o‘zgaradi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-002

[CR-TOOLSET-002](../operations/11-qolip.md#cr-toolset-002) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Maqsad ham ruxsatli va qolip band emas.

**When** qolipchi#2 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mos tarkib va aktual joy bo‘yicha qayta tekshiriladi. QR va fizik qoldiq saqlanadi. Mahsulot aloqasi va transfer tarixi bir tranzaksiyada o‘zgaradi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-003

[CR-TOOLSET-003](../operations/11-qolip.md#cr-toolset-003) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Q2 boshqa ombordagi vositani ko‘chirmoqda.

**When** qolipchi#2 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Ko‘rinish chegarasini kod orqali chetlab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-004

[CR-TOOLSET-004](../operations/11-qolip.md#cr-toolset-004) · P1 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1

**Given** aparatchi#1 kiritgan katalogda mahsulot to‘plami bor. Qolip ishlab turgan orderda band.

**When** qolipchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Ko‘chirish lock bilan zid. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-005

[CR-TOOLSET-005](../operations/11-qolip.md#cr-toolset-005) · P1 · PARTIALLY_COVERED · qolipchi#1 → admin#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. POST product-transfer.

**When** admin#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Q shart. HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-006

[CR-TOOLSET-006](../operations/11-qolip.md#cr-toolset-006) · P1 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. POST product-transfer.

**When** aparatchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Q shart. HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-007

[CR-TOOLSET-007](../operations/11-qolip.md#cr-toolset-007) · P1 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. POST product-transfer.

**When** material_taminotchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Q shart. HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-008

[CR-TOOLSET-008](../operations/11-qolip.md#cr-toolset-008) · P1 · NOT_COVERED · qolipchi#1 → brigader#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. G POST product-transfer qilmoqda.

**When** brigader#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Rol tekshiruvi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-009

[CR-TOOLSET-009](../operations/11-qolip.md#cr-toolset-009) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** qolipchi#1 to‘plamni katalogda yangilaydi.

**Then** Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-010

[CR-TOOLSET-010](../operations/11-qolip.md#cr-toolset-010) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** qolipchi#2 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-011

[CR-TOOLSET-011](../operations/11-qolip.md#cr-toolset-011) · P1 · PARTIALLY_COVERED · qolipchi#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** admin#1 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-012

[CR-TOOLSET-012](../operations/11-qolip.md#cr-toolset-012) · P1 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** qolipchi#1 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-013

[CR-TOOLSET-013](../operations/11-qolip.md#cr-toolset-013) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** admin#1 to‘plamni katalogda yangilaydi.

**Then** Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-014

[CR-TOOLSET-014](../operations/11-qolip.md#cr-toolset-014) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** admin#2 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSET-015

[CR-TOOLSET-015](../operations/11-qolip.md#cr-toolset-015) · P1 · PARTIALLY_COVERED · qolipchi#1 → admin#1 → aparatchi#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. O‘rtadagi xodim tarkibni o‘zgartirdi.

**When** aparatchi#1 avvalgi tayyorlik bilan Start qilmoqchi.

**Then** Eskirgan fingerprint. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSET-016

[CR-TOOLSET-016](../operations/11-qolip.md#cr-toolset-016) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 → aparatchi#1

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. O‘rtadagi xodim tarkibni o‘zgartirdi.

**When** aparatchi#1 avvalgi tayyorlik bilan Start qilmoqchi.

**Then** Eskirgan fingerprint. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTORE-001

[CR-TOOLSTORE-001](../operations/11-qolip.md#cr-toolstore-001) · P1 · NOT_COVERED · qolipchi#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** qolipchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-002

[CR-TOOLSTORE-002](../operations/11-qolip.md#cr-toolstore-002) · P1 · NOT_COVERED · qolipchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** qolipchi#2 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-003

[CR-TOOLSTORE-003](../operations/11-qolip.md#cr-toolstore-003) · P1 · NOT_COVERED · qolipchi#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** admin#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-004

[CR-TOOLSTORE-004](../operations/11-qolip.md#cr-toolstore-004) · P1 · NOT_COVERED · admin#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** qolipchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-005

[CR-TOOLSTORE-005](../operations/11-qolip.md#cr-toolstore-005) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** admin#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-006

[CR-TOOLSTORE-006](../operations/11-qolip.md#cr-toolstore-006) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** admin#2 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-007

[CR-TOOLSTORE-007](../operations/11-qolip.md#cr-toolstore-007) · P1 · NOT_COVERED · aparatchi#1 → qolipchi#1

**Given** aparatchi#1 saqlash katalogida fizik qolip yaratgan. Qolip foydalanishda, tashqi qayta ishlashda yoki custody mos emas.

**When** qolipchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Band vositani yana bir paddonga chiqarish taqiqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTORE-008

[CR-TOOLSTORE-008](../operations/11-qolip.md#cr-toolstore-008) · P1 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 saqlash katalogida fizik qolip yaratgan. Qolip foydalanishda, tashqi qayta ishlashda yoki custody mos emas.

**When** admin#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Band vositani yana bir paddonga chiqarish taqiqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTORE-009

[CR-TOOLSTORE-009](../operations/11-qolip.md#cr-toolstore-009) · P1 · NOT_COVERED · qolipchi#1 → qolipchi#2

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Qolip foydalanishda, tashqi qayta ishlashda yoki custody mos emas.

**When** qolipchi#2 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Band vositani yana bir paddonga chiqarish taqiqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTORE-010

[CR-TOOLSTORE-010](../operations/11-qolip.md#cr-toolstore-010) · P1 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. A arxivdan restore POST qilmoqda.

**When** aparatchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Yot rolga 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTORE-011

[CR-TOOLSTORE-011](../operations/11-qolip.md#cr-toolstore-011) · P1 · NOT_COVERED · qolipchi#1 → brigader#1

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. G arxivni POST bilan o‘zgartirmoqda.

**When** brigader#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** O‘qish huquqi bilan yozolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

### CR-TOOLSTORE-012

[CR-TOOLSTORE-012](../operations/11-qolip.md#cr-toolstore-012) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Katalogdagi ma’lumot yoki biriktirilgan fayl.

**When** qolipchi#2 ma’lumotni o‘qiydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mahsulot, paddon yoki arxivdagi egaga kirish talab qilinadi. Ma’lumot tegishli obyektda. Qoldiq hamda sessionga ta’sir yo‘q. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-013

[CR-TOOLSTORE-013](../operations/11-qolip.md#cr-toolstore-013) · P1 · PARTIALLY_COVERED · qolipchi#1 → admin#1 · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Katalogdagi ma’lumot yoki biriktirilgan fayl.

**When** admin#1 ma’lumotni o‘qiydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mahsulot, paddon yoki arxivdagi egaga kirish talab qilinadi. Ma’lumot tegishli obyektda. Qoldiq hamda sessionga ta’sir yo‘q. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TOOLSTORE-014

[CR-TOOLSTORE-014](../operations/11-qolip.md#cr-toolstore-014) · P1 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Katalogdagi ma’lumot yoki biriktirilgan fayl.

**When** qolipchi#1 ma’lumotni o‘qiydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mahsulot, paddon yoki arxivdagi egaga kirish talab qilinadi. Ma’lumot tegishli obyektda. Qoldiq hamda sessionga ta’sir yo‘q. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · fizik qolip, warehouse, worker, checkout, komplekt va metraj. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
