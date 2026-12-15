# Jonli navbat bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-LIVE-001

[CR-LIVE-001](../operations/16-jonli-navbat.md#cr-live-001) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [F8](../inconsistencies/README.md#f8) · [Q36](../open-questions/README.md#q36)

**Given** tayyorlov_masteri#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T1 ishchi jamoasida navbatni o‘zgartirdi. I1 worker queue oynasi jonli xaritaga obuna bo‘ladi.

**When** tayyorlov_ishchisi#1 preparation/cutting/live uchun live-ticket so‘raydi.

**Then** Biznes qarori ochiq (Q36). Tekshiriladigan kod natijasi — I uchun auth/live-ticket 403. cutting_live handleri I ni tushunadi, lekin V2 bu nuqtaga ticket bilan yetib bormaydi. Oddiy _read qayta ishlashi mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-002

[CR-LIVE-002](../operations/16-jonli-navbat.md#cr-live-002) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1 · [F8](../inconsistencies/README.md#f8) · [Q36](../open-questions/README.md#q36)

**Given** tayyorlov_ishchisi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. I1 bichim ishini o‘zgartirgan. Xuddi shu jamoadagi boshqa yoki ayni login.

**When** tayyorlov_ishchisi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q36). Tekshiriladigan kod natijasi — V2 ticket talab qiladi. HTTP queue ni yangilash bilan jonli ulanishni alohida kuzatish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-003

[CR-LIVE-003](../operations/16-jonli-navbat.md#cr-live-003) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 · [F8](../inconsistencies/README.md#f8) · [Q36](../open-questions/README.md#q36)

**Given** tayyorlov_ishchisi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. I1 bichim ishini o‘zgartirgan. Xuddi shu jamoadagi boshqa yoki ayni login.

**When** tayyorlov_ishchisi#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q36). Tekshiriladigan kod natijasi — V2 ticket talab qiladi. HTTP queue ni yangilash bilan jonli ulanishni alohida kuzatish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-004

[CR-LIVE-004](../operations/16-jonli-navbat.md#cr-live-004) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q53](../open-questions/README.md#q53)

**Given** tayyorlov_ishchisi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T joriy master va jamoa uchun ruxsatli bo‘lishi zarur.

**When** tayyorlov_masteri#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — A’zolik o‘zgarsa connection scope qayta tekshiriladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-005

[CR-LIVE-005](../operations/16-jonli-navbat.md#cr-live-005) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T joriy master va jamoa uchun ruxsatli bo‘lishi zarur.

**When** tayyorlov_masteri#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** A’zolik o‘zgarsa connection scope qayta tekshiriladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-006

[CR-LIVE-006](../operations/16-jonli-navbat.md#cr-live-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q53](../open-questions/README.md#q53)

**Given** tayyorlov_masteri#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T joriy master va jamoa uchun ruxsatli bo‘lishi zarur.

**When** tayyorlov_masteri#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — A’zolik o‘zgarsa connection scope qayta tekshiriladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-009

[CR-LIVE-009](../operations/16-jonli-navbat.md#cr-live-009) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-010

[CR-LIVE-010](../operations/16-jonli-navbat.md#cr-live-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-011

[CR-LIVE-011](../operations/16-jonli-navbat.md#cr-live-011) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-012

[CR-LIVE-012](../operations/16-jonli-navbat.md#cr-live-012) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-013

[CR-LIVE-013](../operations/16-jonli-navbat.md#cr-live-013) · P0 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-014

[CR-LIVE-014](../operations/16-jonli-navbat.md#cr-live-014) · P0 · PARTIALLY_COVERED · admin#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-015

[CR-LIVE-015](../operations/16-jonli-navbat.md#cr-live-015) · P0 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-016

[CR-LIVE-016](../operations/16-jonli-navbat.md#cr-live-016) · P0 · PARTIALLY_COVERED · brigader#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-017

[CR-LIVE-017](../operations/16-jonli-navbat.md#cr-live-017) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-018

[CR-LIVE-018](../operations/16-jonli-navbat.md#cr-live-018) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-019

[CR-LIVE-019](../operations/16-jonli-navbat.md#cr-live-019) · P0 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-020

[CR-LIVE-020](../operations/16-jonli-navbat.md#cr-live-020) · P0 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-021

[CR-LIVE-021](../operations/16-jonli-navbat.md#cr-live-021) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-022

[CR-LIVE-022](../operations/16-jonli-navbat.md#cr-live-022) · P0 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-023

[CR-LIVE-023](../operations/16-jonli-navbat.md#cr-live-023) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-024

[CR-LIVE-024](../operations/16-jonli-navbat.md#cr-live-024) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-025

[CR-LIVE-025](../operations/16-jonli-navbat.md#cr-live-025) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-026

[CR-LIVE-026](../operations/16-jonli-navbat.md#cr-live-026) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-027

[CR-LIVE-027](../operations/16-jonli-navbat.md#cr-live-027) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → qolipchi#1 · [Q53](../open-questions/README.md#q53)

**Given** material_taminotchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** qolipchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-028

[CR-LIVE-028](../operations/16-jonli-navbat.md#cr-live-028) · P0 · PARTIALLY_COVERED · qolipchi#1 → material_taminotchi#1 · [Q53](../open-questions/README.md#q53)

**Given** qolipchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** material_taminotchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-029

[CR-LIVE-029](../operations/16-jonli-navbat.md#cr-live-029) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** aparatchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-030

[CR-LIVE-030](../operations/16-jonli-navbat.md#cr-live-030) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** aparatchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-031

[CR-LIVE-031](../operations/16-jonli-navbat.md#cr-live-031) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** aparatchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-032

[CR-LIVE-032](../operations/16-jonli-navbat.md#cr-live-032) · P0 · NOT_COVERED · material_taminotchi#1 → admin#1 → material_taminotchi#1 · [Q53](../open-questions/README.md#q53)

**Given** material_taminotchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** material_taminotchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-LIVE-033

[CR-LIVE-033](../operations/16-jonli-navbat.md#cr-live-033) · P0 · PARTIALLY_COVERED · admin#1 → sales_manager#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Ishlab chiqarishdagi orderni o‘qish uchun tegishli savdo sessiyasi.

**When** sales_manager#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Faqat ruxsatli aniq yo‘l. Ticketni boshqa private streamga olib o‘tish mumkin emas. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LIVE-034

[CR-LIVE-034](../operations/16-jonli-navbat.md#cr-live-034) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. R uchun faol Cut va shu qurilmadagi o‘z sessiyasi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — auth va production-maps/live yo‘llari alohida ochiq. Faqat o‘z scope bo‘yicha yangilanish kutiladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-004

[CR-WINDOW-004](../operations/16-jonli-navbat.md#cr-window-004) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** rezka_master#1 o‘z profilida order kartasini ochadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-005

[CR-WINDOW-005](../operations/16-jonli-navbat.md#cr-window-005) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** aparatchi#1 o‘z profilida order kartasini ochadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-006

[CR-WINDOW-006](../operations/16-jonli-navbat.md#cr-window-006) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** rezka_master#1 o‘z profilida order kartasini ochadi.

**Then** Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-007

[CR-WINDOW-007](../operations/16-jonli-navbat.md#cr-window-007) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** rezka_master#2 o‘z profilida order kartasini ochadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-008

[CR-WINDOW-008](../operations/16-jonli-navbat.md#cr-window-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. Yengil ro‘yxat, qidiruv, tartib va cursor.

**When** aparatchi#1 qidiruv bilan navbat sahifasini yangilaydi.

**Then** Og‘ir maplar yuklanmasdan ham tartib saqlanadi. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-WINDOW-009

[CR-WINDOW-009](../operations/16-jonli-navbat.md#cr-window-009) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** aparatchi#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-010

[CR-WINDOW-010](../operations/16-jonli-navbat.md#cr-window-010) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** aparatchi#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-011

[CR-WINDOW-011](../operations/16-jonli-navbat.md#cr-window-011) · P1 · PARTIALLY_COVERED · admin#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** rezka_master#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WINDOW-012

[CR-WINDOW-012](../operations/16-jonli-navbat.md#cr-window-012) · P1 · PARTIALLY_COVERED · brigader#1 → rezka_master#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** rezka_master#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-001

[CR-REPLAY-001](../operations/16-jonli-navbat.md#cr-replay-001) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-002

[CR-REPLAY-002](../operations/16-jonli-navbat.md#cr-replay-002) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-003

[CR-REPLAY-003](../operations/16-jonli-navbat.md#cr-replay-003) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-004

[CR-REPLAY-004](../operations/16-jonli-navbat.md#cr-replay-004) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-005

[CR-REPLAY-005](../operations/16-jonli-navbat.md#cr-replay-005) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-006

[CR-REPLAY-006](../operations/16-jonli-navbat.md#cr-replay-006) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-007

[CR-REPLAY-007](../operations/16-jonli-navbat.md#cr-replay-007) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-008

[CR-REPLAY-008](../operations/16-jonli-navbat.md#cr-replay-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** aparatchi#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-009

[CR-REPLAY-009](../operations/16-jonli-navbat.md#cr-replay-009) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-010

[CR-REPLAY-010](../operations/16-jonli-navbat.md#cr-replay-010) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-011

[CR-REPLAY-011](../operations/16-jonli-navbat.md#cr-replay-011) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-012

[CR-REPLAY-012](../operations/16-jonli-navbat.md#cr-replay-012) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R o‘z Cut uchun to‘g‘ridan-to‘g‘ri GET replay yuboradi.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** R live/sequence ruxsatli, replay yo‘li ro‘yxatda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-013

[CR-REPLAY-013](../operations/16-jonli-navbat.md#cr-replay-013) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R o‘z Cut uchun to‘g‘ridan-to‘g‘ri GET replay yuboradi.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** R live/sequence ruxsatli, replay yo‘li ro‘yxatda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-014

[CR-REPLAY-014](../operations/16-jonli-navbat.md#cr-replay-014) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R o‘z Cut uchun to‘g‘ridan-to‘g‘ri GET replay yuboradi.

**When** rezka_master#2 from_rev va to_rev bilan replay so‘raydi.

**Then** R live/sequence ruxsatli, replay yo‘li ro‘yxatda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-015

[CR-REPLAY-015](../operations/16-jonli-navbat.md#cr-replay-015) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** aparatchi#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-016

[CR-REPLAY-016](../operations/16-jonli-navbat.md#cr-replay-016) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q31](../open-questions/README.md#q31)

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-017

[CR-REPLAY-017](../operations/16-jonli-navbat.md#cr-replay-017) · P1 · NOT_COVERED · aparatchi#1 → material_taminotchi#1 · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** material_taminotchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-018

[CR-REPLAY-018](../operations/16-jonli-navbat.md#cr-replay-018) · P1 · NOT_COVERED · aparatchi#1 → qolipchi#1 · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** qolipchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-019

[CR-REPLAY-019](../operations/16-jonli-navbat.md#cr-replay-019) · P1 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** tayyorlov_masteri#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-020

[CR-REPLAY-020](../operations/16-jonli-navbat.md#cr-replay-020) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. to_rev kichik yoki canonical bo‘lmagan apparat.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-021

[CR-REPLAY-021](../operations/16-jonli-navbat.md#cr-replay-021) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. to_rev kichik yoki canonical bo‘lmagan apparat.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-022

[CR-REPLAY-022](../operations/16-jonli-navbat.md#cr-replay-022) · P1 · NOT_COVERED · admin#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Aga tegishli scope, uzilishning oldingi va yangi revisioni mavjud.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa profil tokeni olinmaydi. Replay oynasidan chiqilsa snapshot kerak. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-023

[CR-REPLAY-023](../operations/16-jonli-navbat.md#cr-replay-023) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Aga tegishli scope, uzilishning oldingi va yangi revisioni mavjud.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa profil tokeni olinmaydi. Replay oynasidan chiqilsa snapshot kerak. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPLAY-024

[CR-REPLAY-024](../operations/16-jonli-navbat.md#cr-replay-024) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R navbati eskirgan.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Masterga replay ochilmagan. O‘z navbatini GET orqali tiklash mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-025

[CR-REPLAY-025](../operations/16-jonli-navbat.md#cr-replay-025) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R navbati eskirgan.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Masterga replay ochilmagan. O‘z navbatini GET orqali tiklash mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

### CR-REPLAY-026

[CR-REPLAY-026](../operations/16-jonli-navbat.md#cr-replay-026) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q31](../open-questions/README.md#q31)

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Master Cut navbatini o‘zgartirgan.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — G ning ushbu endpointga alohida ruxsati va eski scope qayta tekshiriladi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
