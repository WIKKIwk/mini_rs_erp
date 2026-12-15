# Tayyorlov materiali bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-PRECEIPT-005

[CR-PRECEIPT-005](../operations/06-tayyorlov-materiali.md#cr-preceipt-005) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q16](../open-questions/README.md#q16)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. T2 ham o‘ziga mos ombor va item bilan T1 ning request_id qiymatini ishlatadi.

**When** tayyorlov_masteri#2 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q16). Tekshiriladigan kod natijasi — Qaytarish kaliti owner bilan cheklangan. T2 mustaqil operatsiya ochishi mumkin. Bir fizik kirimga mosligini alohida solishtirish kerak. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRECEIPT-006

[CR-PRECEIPT-006](../operations/06-tayyorlov-materiali.md#cr-preceipt-006) · P0 · NOT_COVERED · werka#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** werka#1 ishtirokidagi material va qabul joyi ma’lum. ERP transfer received. T ga berilgan destination, eligible Seriyo lot.

**When** tayyorlov_masteri#1 transferni tayyorlovga qabul qiladi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Transferni bloklash va qayta o‘qish talab qilinadi. Faqat mos lotlar receipt bilan bog‘lanadi. Oldin qabul qilingan bo‘lsa dublikat yaratilmaydi. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRECEIPT-007

[CR-PRECEIPT-007](../operations/06-tayyorlov-materiali.md#cr-preceipt-007) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** material_taminotchi#1 ishtirokidagi material va qabul joyi ma’lum. ERP transfer received. T ga berilgan destination, eligible Seriyo lot.

**When** tayyorlov_masteri#1 transferni tayyorlovga qabul qiladi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Transferni bloklash va qayta o‘qish talab qilinadi. Faqat mos lotlar receipt bilan bog‘lanadi. Oldin qabul qilingan bo‘lsa dublikat yaratilmaydi. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRECEIPT-008

[CR-PRECEIPT-008](../operations/06-tayyorlov-materiali.md#cr-preceipt-008) · P0 · NOT_COVERED · werka#1 → tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q43](../open-questions/README.md#q43)

**Given** werka#1 ishtirokidagi material va qabul joyi ma’lum. T1 ayrim lotlarni oldi, T2 da ham destination bor.

**When** tayyorlov_masteri#2 transferga accept yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T2 uchun qolgan mos lot yoki avvalgi o‘z receipt i kerak. Bir stock uchun ikkinchi receipt yaratilmasligi tekshirilsin. Mos lot bo‘lmasa konflikt. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRECEIPT-009

[CR-PRECEIPT-009](../operations/06-tayyorlov-materiali.md#cr-preceipt-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. GScale simple ishlatilmoqda.

**When** tayyorlov_masteri#1 simple tarozi kirimini tasdiqlaydi.

**Then** Exclusive warehouse va assigned item qayta tekshiriladi. Kirim, owner, initial_kg, stock va tegishli amallar bir transactionda. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRECEIPT-010

[CR-PRECEIPT-010](../operations/06-tayyorlov-materiali.md#cr-preceipt-010) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Tayyorlov receipts endpointi.

**When** tayyorlov_ishchisi#1 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning o‘rniga boshqa rol kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PRECEIPT-011

[CR-PRECEIPT-011](../operations/06-tayyorlov-materiali.md#cr-preceipt-011) · P0 · NOT_COVERED · tayyorlov_masteri#1 → werka#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Tayyorlov receipts endpointi.

**When** werka#1 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning o‘rniga boshqa rol kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PRECEIPT-012

[CR-PRECEIPT-012](../operations/06-tayyorlov-materiali.md#cr-preceipt-012) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Tayyorlov receipts endpointi.

**When** material_taminotchi#1 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning o‘rniga boshqa rol kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PCONSUME-005

[CR-PCONSUME-005](../operations/06-tayyorlov-materiali.md#cr-pconsume-005) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q16](../open-questions/README.md#q16)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. O‘sha order, ikkalasiga mos hisob qatlami, T2 ning o‘z lotlari, alohida owner.

**When** tayyorlov_masteri#2 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q16). Tekshiriladigan kod natijasi — Dublikat to‘sig‘i owner_ref va order_id bo‘yicha. T2 shartlarni bajarsa ikkinchi mustaqil sarf mumkin. Order bo‘yicha umumiy foiz va kg ni solishtirish zarur. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PCONSUME-006

[CR-PCONSUME-006](../operations/06-tayyorlov-materiali.md#cr-pconsume-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. D mas’uliyatni yechdi, mos qatlam qolmadi. Yangi request.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Yangi sarf scope tekshiruvidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PCONSUME-007

[CR-PCONSUME-007](../operations/06-tayyorlov-materiali.md#cr-pconsume-007) · P0 · PARTIALLY_COVERED · brigader#1 → tayyorlov_masteri#1

**Given** brigader#1 bilan bog‘liq material yoki order tayyor. Buyurtma kg o‘zgargan yoki order tugagan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Eski kutilgan kg qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PCONSUME-008

[CR-PCONSUME-008](../operations/06-tayyorlov-materiali.md#cr-pconsume-008) · P0 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1

**Given** admin#1 bilan bog‘liq material yoki order tayyor. Buyurtma kg o‘zgargan yoki order tugagan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Eski kutilgan kg qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PCONSUME-009

[CR-PCONSUME-009](../operations/06-tayyorlov-materiali.md#cr-pconsume-009) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** material_taminotchi#1 bilan bog‘liq material yoki order tayyor. Lotga buyurtma biriktirilgan, apparatda ishlatilgan yoki bo‘lingan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Qulf kutilgan bo‘lsa ham AVAILABLE_STOCK qayta o‘qiladi. Yaroqsiz lot tashlab ketiladi. Boshqa lot yetmasa rollback, yetsa faqat o‘shalardan sarf. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PCONSUME-010

[CR-PCONSUME-010](../operations/06-tayyorlov-materiali.md#cr-pconsume-010) · P0 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** aparatchi#1 bilan bog‘liq material yoki order tayyor. Lotga buyurtma biriktirilgan, apparatda ishlatilgan yoki bo‘lingan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Qulf kutilgan bo‘lsa ham AVAILABLE_STOCK qayta o‘qiladi. Yaroqsiz lot tashlab ketiladi. Boshqa lot yetmasa rollback, yetsa faqat o‘shalardan sarf. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PCONSUME-011

[CR-PCONSUME-011](../operations/06-tayyorlov-materiali.md#cr-pconsume-011) · P0 · NOT_COVERED · homashyo_rezkachi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** homashyo_rezkachi#1 bilan bog‘liq material yoki order tayyor. Lotga buyurtma biriktirilgan, apparatda ishlatilgan yoki bo‘lingan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Qulf kutilgan bo‘lsa ham AVAILABLE_STOCK qayta o‘qiladi. Yaroqsiz lot tashlab ketiladi. Boshqa lot yetmasa rollback, yetsa faqat o‘shalardan sarf. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PCONSUME-012

[CR-PCONSUME-012](../operations/06-tayyorlov-materiali.md#cr-pconsume-012) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Tayyorlov consumption uchun T zarur.

**When** tayyorlov_ishchisi#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PCONSUME-013

[CR-PCONSUME-013](../operations/06-tayyorlov-materiali.md#cr-pconsume-013) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Tayyorlov consumption uchun T zarur.

**When** aparatchi#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PCONSUME-014

[CR-PCONSUME-014](../operations/06-tayyorlov-materiali.md#cr-pconsume-014) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Tayyorlov consumption uchun T zarur.

**When** material_taminotchi#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-002

[CR-PREVERSE-002](../operations/06-tayyorlov-materiali.md#cr-preverse-002) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. T2 yangi master yoki boshqa egadir.

**When** tayyorlov_masteri#2 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — receipt.owner_ref eski T1 ga tegishli. Jamoa meros bo‘lsa ham kirim boshqa. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-003

[CR-PREVERSE-003](../operations/06-tayyorlov-materiali.md#cr-preverse-003) · P0 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. T2 yangi master yoki boshqa egadir.

**When** tayyorlov_masteri#2 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — receipt.owner_ref eski T1 ga tegishli. Jamoa meros bo‘lsa ham kirim boshqa. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-004

[CR-PREVERSE-004](../operations/06-tayyorlov-materiali.md#cr-preverse-004) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Yangi request, allaqachon qaytarilgan yoki lot ishlatilgan.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Qayta reversal yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-005

[CR-PREVERSE-005](../operations/06-tayyorlov-materiali.md#cr-preverse-005) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-006

[CR-PREVERSE-006](../operations/06-tayyorlov-materiali.md#cr-preverse-006) · P0 · NOT_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-007

[CR-PREVERSE-007](../operations/06-tayyorlov-materiali.md#cr-preverse-007) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-008

[CR-PREVERSE-008](../operations/06-tayyorlov-materiali.md#cr-preverse-008) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-009

[CR-PREVERSE-009](../operations/06-tayyorlov-materiali.md#cr-preverse-009) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Tayyorlov kirim egasi emas.

**When** material_taminotchi#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-010

[CR-PREVERSE-010](../operations/06-tayyorlov-materiali.md#cr-preverse-010) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Tayyorlov kirim egasi emas.

**When** tayyorlov_ishchisi#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PREVERSE-011

[CR-PREVERSE-011](../operations/06-tayyorlov-materiali.md#cr-preverse-011) · P0 · NOT_COVERED · tayyorlov_masteri#1 → werka#1

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Tayyorlov kirim egasi emas.

**When** werka#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-001

[CR-RESP-001](../operations/06-tayyorlov-materiali.md#cr-resp-001) · P1 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. D katalog oilasini mavjud T1 ga biriktirgan.

**When** tayyorlov_masteri#1 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Faqat mos qatlamlar, yangi scope va ro‘yxat. O‘qish xaritani o‘zgartirmaydi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-002

[CR-RESP-002](../operations/06-tayyorlov-materiali.md#cr-resp-002) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. D T1 biriktirishini yechdi. Eski order ID bilan so‘rov.

**When** tayyorlov_masteri#1 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Eski scope yaramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-003

[CR-RESP-003](../operations/06-tayyorlov-materiali.md#cr-resp-003) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. D mas’uliyatni T2 ga ko‘chirdi.

**When** tayyorlov_masteri#2 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T2 uchun mos qatlam kerak. T1 tarixi ko‘chirilmaydi. Faqat mos qatlamlar, yangi scope va ro‘yxat. O‘qish xaritani o‘zgartirmaydi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-RESP-004

[CR-RESP-004](../operations/06-tayyorlov-materiali.md#cr-resp-004) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. T2 da mos mas’uliyat yo‘q.

**When** tayyorlov_masteri#2 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Faqat umumiy material ko‘rinishi orderga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-005

[CR-RESP-005](../operations/06-tayyorlov-materiali.md#cr-resp-005) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Bir xil T, material oilasi va amaldagi katalog.

**When** admin#1 biriktirishni takrorlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — ON CONFLICT tegishli nomni yangilaydi. Bitta (role, ref, material_id) yozuvi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-006

[CR-RESP-006](../operations/06-tayyorlov-materiali.md#cr-resp-006) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Bir xil T, material oilasi va amaldagi katalog.

**When** admin#2 biriktirishni takrorlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — ON CONFLICT tegishli nomni yangilaydi. Bitta (role, ref, material_id) yozuvi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-007

[CR-RESP-007](../operations/06-tayyorlov-materiali.md#cr-resp-007) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Mas’uliyat beruvchi admin marshruti.

**When** tayyorlov_masteri#1 o‘zi uchun mas’uliyat yozadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Rol yoki AdminAccess mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-008

[CR-RESP-008](../operations/06-tayyorlov-materiali.md#cr-resp-008) · P1 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Mas’uliyat beruvchi admin marshruti.

**When** brigader#1 o‘zi uchun mas’uliyat yozadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Rol yoki AdminAccess mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-009

[CR-RESP-009](../operations/06-tayyorlov-materiali.md#cr-resp-009) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Mas’uliyat beruvchi admin marshruti.

**When** tayyorlov_masteri#1 o‘zi uchun mas’uliyat yozadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Rol yoki AdminAccess mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-010

[CR-RESP-010](../operations/06-tayyorlov-materiali.md#cr-resp-010) · P1 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1 → admin#1 · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. T faol orderlar oynasini ko‘ryapti. D biriktirishni olib tashladi.

**When** admin#1 biriktirishni yechadi va T live javobni oladi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Scope o‘zgarishi snapshotga olib keladi. T oynasidan mos kelmay qolgan qator chiqadi. Ishlab chiqarish orderi o‘chmaydi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-RESP-011

[CR-RESP-011](../operations/06-tayyorlov-materiali.md#cr-resp-011) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Rahbar joriy master uchun mas’uliyatni almashtirmoqda.

**When** D1 mas’ulni o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning oldingi o‘qishi yangi ruxsat uchun dalil emas. Yaroqli almashuvdan so‘ng eski ro‘yxat va detail qayta tekshiriladi. O‘tgan sarf muallifi saqlanadi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SERIYO-002

[CR-SERIYO-002](../operations/06-tayyorlov-materiali.md#cr-seriyo-002) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Boshqa master yaratilgan materialga egalik qilmaydi.

**When** tayyorlov_masteri#2 nom yoki ombor doirasini o‘zgartiradi.

**Then** O‘qiluvchi katalog tahrir huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-SERIYO-003

[CR-SERIYO-003](../operations/06-tayyorlov-materiali.md#cr-seriyo-003) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Ombor versiyasi eskirgan yoki begona scope.

**When** tayyorlov_masteri#1 nom yoki ombor doirasini o‘zgartiradi.

**Then** Butun to‘plam saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-SERIYO-004

[CR-SERIYO-004](../operations/06-tayyorlov-materiali.md#cr-seriyo-004) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Bog‘lanish yoki foydalanish tarixi saqlangan.

**When** tayyorlov_masteri#1 ishlatilgan materialni o‘chiradi.

**Then** Tarix yo‘qolmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-SERIYO-006

[CR-SERIYO-006](../operations/06-tayyorlov-materiali.md#cr-seriyo-006) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Master material boshqaruvi.

**When** tayyorlov_ishchisi#1 Seriyo nomini tahrirlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-SERIYO-007

[CR-SERIYO-007](../operations/06-tayyorlov-materiali.md#cr-seriyo-007) · P1 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Master material boshqaruvi.

**When** material_taminotchi#1 Seriyo nomini tahrirlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FORMULA-005

[CR-FORMULA-005](../operations/06-tayyorlov-materiali.md#cr-formula-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Variantni orderdan ajratish.

**When** tayyorlov_masteri#1 variantni orderdan olib tashlaydi.

**Then** O‘chirish nishoni katalog yoki orderligini ajratish zarur. Joriy doira aloqasi olib tashlansa tarixiy retsept va boshqa orderni saqlash tekshirilsin. T shnek ulushlari, qo‘shimchalar va aktiv variantni tekshiradi. Chopda asl revision so‘raladi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-FORMULA-006

[CR-FORMULA-006](../operations/06-tayyorlov-materiali.md#cr-formula-006) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. T2 katalogda T1 ga tegishli manba ID ni o‘z orderiga ko‘chirmoqchi.

**When** tayyorlov_masteri#2 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** owner_ref va katalog manbasi filtri. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FORMULA-007

[CR-FORMULA-007](../operations/06-tayyorlov-materiali.md#cr-formula-007) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Tayyorlov shnek tarkibi yoki qo‘shimchasi.

**When** tayyorlov_ishchisi#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FORMULA-008

[CR-FORMULA-008](../operations/06-tayyorlov-materiali.md#cr-formula-008) · P1 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Tayyorlov shnek tarkibi yoki qo‘shimchasi.

**When** aparatchi#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FORMULA-009

[CR-FORMULA-009](../operations/06-tayyorlov-materiali.md#cr-formula-009) · P1 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Tayyorlov shnek tarkibi yoki qo‘shimchasi.

**When** material_taminotchi#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FORMULA-010

[CR-FORMULA-010](../operations/06-tayyorlov-materiali.md#cr-formula-010) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Mas’uliyat o‘zgargan.

**When** tayyorlov_masteri#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Yangi tanlov mas’uliyatga bog‘liq. Tarix saqlanadi. Bitta doiradagi o‘zgarish yangi revision bilan qaytadi. O‘tgan rulon nusxasi va boshqa order o‘zgarishsiz. T shnek ulushlari, qo‘shimchalar va aktiv variantni tekshiradi. Chopda asl revision so‘raladi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-FPRINT-001

[CR-FPRINT-001](../operations/06-tayyorlov-materiali.md#cr-fprint-001) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. Material va revision mos.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Variant LG, ulush 30%, tarkib 88%. Snapshotda owner, variant, revision va foizlar saqlanadi. Keyingi nom yoki retsept tahriri eski nusxani qayta yozmaydi. T jurnal, I bichim rejasida tegishli tarkib nusxasini tekshiradi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FPRINT-002

[CR-FPRINT-002](../operations/06-tayyorlov-materiali.md#cr-fprint-002) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. Scope yoki reference yaroqsiz.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FPRINT-003

[CR-FPRINT-003](../operations/06-tayyorlov-materiali.md#cr-fprint-003) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. Boshqa owner ning reference qiymati.

**When** tayyorlov_masteri#2 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Formula ownership. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FPRINT-004

[CR-FPRINT-004](../operations/06-tayyorlov-materiali.md#cr-fprint-004) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. D aynan shu oilani yechgan. Yangi snapshot so‘ralmoqda.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Orderda mas’uliyat yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-FPRINT-005

[CR-FPRINT-005](../operations/06-tayyorlov-materiali.md#cr-fprint-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. I avvalgi bichimni ko‘rgan, T retseptni yangiladi.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Avvalgi I job plan nusxasi saqlanadi. Snapshotda owner, variant, revision va foizlar saqlanadi. Keyingi nom yoki retsept tahriri eski nusxani qayta yozmaydi. T jurnal, I bichim rejasida tegishli tarkib nusxasini tekshiradi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PJOURNAL-002

[CR-PJOURNAL-002](../operations/06-tayyorlov-materiali.md#cr-pjournal-002) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Boshqa owner o‘z sahifasini ochadi.

**When** tayyorlov_masteri#2 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T1 ning yozuvi boshqa ownerga qo‘shilmaydi. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PJOURNAL-003

[CR-PJOURNAL-003](../operations/06-tayyorlov-materiali.md#cr-pjournal-003) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_ishchisi#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Bichim I1 tomonidan jamoaga topshirilgan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Receipt actor T1 bo‘lsa T1 jurnalida, worker orqali alohida cutting history da. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PJOURNAL-004

[CR-PJOURNAL-004](../operations/06-tayyorlov-materiali.md#cr-pjournal-004) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Rulon kesilgan yoki inventar joyi almashgan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Jurnal original event bo‘yicha. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PJOURNAL-005

[CR-PJOURNAL-005](../operations/06-tayyorlov-materiali.md#cr-pjournal-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Rulon kesilgan yoki inventar joyi almashgan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Jurnal original event bo‘yicha. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PJOURNAL-006

[CR-PJOURNAL-006](../operations/06-tayyorlov-materiali.md#cr-pjournal-006) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2 · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T2 jamoaga voris.

**When** tayyorlov_masteri#2 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Jurnal owner_ref saqlanadi. Eski T1 yozuvi T2 ning o‘z jurnaliga o‘tmaydi. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PJOURNAL-007

[CR-PJOURNAL-007](../operations/06-tayyorlov-materiali.md#cr-pjournal-007) · P1 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T ishlab chiqarish jurnali. Inventar va I kunligi mustaqil.

**When** material_taminotchi#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PJOURNAL-008

[CR-PJOURNAL-008](../operations/06-tayyorlov-materiali.md#cr-pjournal-008) · P1 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T ishlab chiqarish jurnali. Inventar va I kunligi mustaqil.

**When** aparatchi#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-PJOURNAL-009

[CR-PJOURNAL-009](../operations/06-tayyorlov-materiali.md#cr-pjournal-009) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T ishlab chiqarish jurnali. Inventar va I kunligi mustaqil.

**When** tayyorlov_ishchisi#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-NOTES-006

[CR-NOTES-006](../operations/06-tayyorlov-materiali.md#cr-notes-006) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. A faol Cut da, roll uchun rezka_worker tanlandi.

**When** aparatchi#1 barcode bilan izohlarni so‘raydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — A ning viewer turi rezka_worker. Faqat ruxsatli text va revision. Scan o‘zi stock yoki journalni yozmaydi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-NOTES-007

[CR-NOTES-007](../operations/06-tayyorlov-materiali.md#cr-notes-007) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. A faqat Bosma, queue.read bor.

**When** aparatchi#1 barcode bilan izohlarni so‘raydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — HTTP muvaffaqiyatli, ikkala note null. Faqat ruxsatli text va revision. Scan o‘zi stock yoki journalni yozmaydi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-NOTES-008

[CR-NOTES-008](../operations/06-tayyorlov-materiali.md#cr-notes-008) · P1 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Inventory dagi mos rulon, auditoriya P ni o‘z ichiga oladi yoki ochiq.

**When** material_taminotchi#1 inventar receipt izohini yangilaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — P roll izohini yozadi, auditoriya o‘zgarmaydi. T ownership saqlanadi, revision ortadi. Scope dan tashqari nishon yoki eski revision bo‘lsa hammasi rad. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-NOTES-009

[CR-NOTES-009](../operations/06-tayyorlov-materiali.md#cr-notes-009) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Ikkinchi shaxs birinchi bo‘lib yangi matnni yozdi. Joriy so‘rovda eski revision.

**When** tayyorlov_masteri#1 eski revision bilan o‘sha izohni saqlaydi.

**Then** Stale write. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-NOTES-010

[CR-NOTES-010](../operations/06-tayyorlov-materiali.md#cr-notes-010) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1

**Given** material_taminotchi#1 izohli rulon yoki batch tayyorlagan. Ikkinchi shaxs birinchi bo‘lib yangi matnni yozdi. Joriy so‘rovda eski revision.

**When** material_taminotchi#1 eski revision bilan o‘sha izohni saqlaydi.

**Then** Stale write. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

### CR-NOTES-011

[CR-NOTES-011](../operations/06-tayyorlov-materiali.md#cr-notes-011) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. I login yo‘li scan notes ni o‘z ichiga olmaydi.

**When** tayyorlov_ishchisi#1 barcode bilan izohlarni so‘raydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — I job label endpointi boshqacha. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.
