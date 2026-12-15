# Rulon kesish bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-SPLIT-003

[CR-SPLIT-003](../operations/07-rulon-kesish.md#cr-split-003) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Ikkala xodim omborga biriktirilgan, H1 parent ni oldin commit qildi.

**When** homashyo_rezkachi#2 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Qulfdan keyin consumed. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLIT-004

[CR-SPLIT-004](../operations/07-rulon-kesish.md#cr-split-004) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2 · [Q44](../open-questions/README.md#q44)

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. H2 H1 hosil qilgan available bolani yana ajratadi.

**When** homashyo_rezkachi#2 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Oldingi saved nusxa o‘zgarmaydi. Yangi ombor ruxsati va o‘lchovlar kerak. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SPLIT-008

[CR-SPLIT-008](../operations/07-rulon-kesish.md#cr-split-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → homashyo_rezkachi#1 · [Q44](../open-questions/README.md#q44)

**Given** material_taminotchi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Oddiy rulon orderga bog‘langan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Boshqa orderga yuborilsa konflikt. Aks holda mos bog‘lanish bolalar bo‘yicha ko‘chadi. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SPLIT-009

[CR-SPLIT-009](../operations/07-rulon-kesish.md#cr-split-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1 · [Q44](../open-questions/README.md#q44)

**Given** tayyorlov_masteri#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Oddiy rulon orderga bog‘langan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Boshqa orderga yuborilsa konflikt. Aks holda mos bog‘lanish bolalar bo‘yicha ko‘chadi. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SPLIT-010

[CR-SPLIT-010](../operations/07-rulon-kesish.md#cr-split-010) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → aparatchi#1

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** aparatchi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLIT-011

[CR-SPLIT-011](../operations/07-rulon-kesish.md#cr-split-011) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → rezka_master#1

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** rezka_master#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLIT-012

[CR-SPLIT-012](../operations/07-rulon-kesish.md#cr-split-012) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → tayyorlov_masteri#1

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** tayyorlov_masteri#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLIT-013

[CR-SPLIT-013](../operations/07-rulon-kesish.md#cr-split-013) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → admin#1

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** admin#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLIT-014

[CR-SPLIT-014](../operations/07-rulon-kesish.md#cr-split-014) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → tayyorlov_ishchisi#1

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. H ning oddiy rulonida I uchun T egasi va rejasi yo‘q.

**When** tayyorlov_ishchisi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** I faqat master manbasini yechadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-005

[CR-GUIDED-005](../operations/07-rulon-kesish.md#cr-guided-005) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q15](../open-questions/README.md#q15)

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. T1 I1 apparatini katta kesimdan kichikka o‘tkazdi. Paused bichim yo‘q.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** Biznes qarori ochiq (Q15). Tekshiriladigan kod natijasi — Amaldagi apparat va retained master hal qiladi. Kichik kesim shartlari mos bo‘lsa mumkin. Kunlikda eski katta kesim qanday qolishini alohida tekshirish zarur. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-GUIDED-006

[CR-GUIDED-006](../operations/07-rulon-kesish.md#cr-guided-006) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. I2 ning jamoa masteri boshqa. Bir xil ombor bo‘lsa ham original preparation_owner_ref farq qiladi.

**When** tayyorlov_ishchisi#2 tavsiya qilingan bosqichda split yuboradi.

**Then** Master tengligi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-007

[CR-GUIDED-007](../operations/07-rulon-kesish.md#cr-guided-007) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → homashyo_rezkachi#1

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Guided rulon. H omborga ruxsatli.

**When** homashyo_rezkachi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** H scope da guided cut ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-008

[CR-GUIDED-008](../operations/07-rulon-kesish.md#cr-guided-008) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. Guided rulon. H omborga ruxsatli.

**When** homashyo_rezkachi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** H scope da guided cut ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-009

[CR-GUIDED-009](../operations/07-rulon-kesish.md#cr-guided-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. Eski 2–100 kadrli variantsiz bichim va to‘g‘ri revision.

**When** tayyorlov_masteri#1 eski rulonga sxemani tasdiqlaydi.

**Then** Eski manba uchun kadr tartibi tasdiqlanadi. Split hali yo‘q. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-012

[CR-GUIDED-012](../operations/07-rulon-kesish.md#cr-guided-012) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → admin#1

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Katta bosqichdan chiqqan ko‘p kadrli bola, requires_rezka=true.

**When** admin#1 bolani orderga biriktiradi.

**Then** Tayyor rulon sifatida ishlatilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-013

[CR-GUIDED-013](../operations/07-rulon-kesish.md#cr-guided-013) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → material_taminotchi#1

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Katta bosqichdan chiqqan ko‘p kadrli bola, requires_rezka=true.

**When** material_taminotchi#1 bolani orderga biriktiradi.

**Then** Tayyor rulon sifatida ishlatilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-014

[CR-GUIDED-014](../operations/07-rulon-kesish.md#cr-guided-014) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 → tayyorlov_ishchisi#1 · [Q44](../open-questions/README.md#q44)

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Kichik apparat ishchisi I2 tugatgan, bolada qayta kesish yo‘q.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Layout tugagan, qayta split o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-GUIDED-015

[CR-GUIDED-015](../operations/07-rulon-kesish.md#cr-guided-015) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q44](../open-questions/README.md#q44)

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. I reja bo‘yicha ishlayapti, T buyurtma uchun mas’ul.

**When** T1 I1 nomidan guided split yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Reja tuzuvchi I loginisiz ishchi qirqimini bajarolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-003

[CR-DIFF-003](../operations/07-rulon-kesish.md#cr-diff-003) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. H2 boshqa xodimning issue_id sini olgan.

**When** homashyo_rezkachi#2 H1 issue si bilan split qiladi.

**Then** owner_ref to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-004

[CR-DIFF-004](../operations/07-rulon-kesish.md#cr-diff-004) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#1

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. O‘z issue si, ammo o‘lchovlar o‘zgargan.

**When** homashyo_rezkachi#1 yangi o‘lchov bilan eski issue ni qo‘llaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-005

[CR-DIFF-005](../operations/07-rulon-kesish.md#cr-diff-005) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#1 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-006

[CR-DIFF-006](../operations/07-rulon-kesish.md#cr-diff-006) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#2 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-007

[CR-DIFF-007](../operations/07-rulon-kesish.md#cr-diff-007) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → tayyorlov_ishchisi#1

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#1 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-008

[CR-DIFF-008](../operations/07-rulon-kesish.md#cr-diff-008) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#1 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-DIFF-009

[CR-DIFF-009](../operations/07-rulon-kesish.md#cr-diff-009) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → homashyo_rezkachi#1

**Given** tayyorlov_ishchisi#1 manba bilan natija kg teng emasligini aniqlagan. I1 uchun katta yoki kichik tayyorlov bichimi, H1 da faqat mustaqil qirqim bor.

**When** H1 tayyorlovning guided bosqichidagi farqni I1 o‘rniga yozmoqchi.

**Then** Mustaqil qirqim vakolati tayyorlov jamoasi nomidan operatsiya bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLITQR-001

[CR-SPLITQR-001](../operations/07-rulon-kesish.md#cr-splitqr-001) · P1 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#1

**Given** homashyo_rezkachi#1 ning muvaffaqiyatli split yozuvi bor. Bola keyinchalik boshqa kesimga ketgan.

**When** homashyo_rezkachi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Original 39 kg saqlanadi. Saqlangan o‘lchovlardan chop. Joriy stockdan qayta hisoblanmaydi. Kirim va split takrorlanmaydi. Qurilma javobi noaniq bo‘lsa ayni bola kodi bilan qayta chop.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLITQR-002

[CR-SPLITQR-002](../operations/07-rulon-kesish.md#cr-splitqr-002) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. I1 o‘z katta splitini so‘raydi.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Saqlangan o‘lchovlardan chop. Joriy stockdan qayta hisoblanmaydi. Kirim va split takrorlanmaydi. Qurilma javobi noaniq bo‘lsa ayni bola kodi bilan qayta chop.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLITQR-004

[CR-SPLITQR-004](../operations/07-rulon-kesish.md#cr-splitqr-004) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. So‘ralgan split boshqa kesim ishchisiniki.

**When** tayyorlov_ishchisi#2 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLITQR-005

[CR-SPLITQR-005](../operations/07-rulon-kesish.md#cr-splitqr-005) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. So‘ralgan split boshqa kesim ishchisiniki.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLITQR-007

[CR-SPLITQR-007](../operations/07-rulon-kesish.md#cr-splitqr-007) · P1 · PARTIALLY_COVERED · homashyo_rezkachi#1 → tayyorlov_ishchisi#1

**Given** homashyo_rezkachi#1 ning muvaffaqiyatli split yozuvi bor. Ref bir xil bo‘lsa ham role farq qiladi.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-SPLITQR-008

[CR-SPLITQR-008](../operations/07-rulon-kesish.md#cr-splitqr-008) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q17](../open-questions/README.md#q17)

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. T I ni boshqa apparatga o‘tkazdi. I faol va o‘z saved id sini biladi.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Biznes qarori ochiq (Q17). Tekshiriladigan kod natijasi — Saved yo‘li joriy jamoa, apparat va omborni qayta yuklamaydi. Saqlangan o‘lchovlardan chop. Joriy stockdan qayta hisoblanmaydi. Kirim va split takrorlanmaydi. Qurilma javobi noaniq bo‘lsa ayni bola kodi bilan qayta chop.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-REPACK-002

[CR-REPACK-002](../operations/07-rulon-kesish.md#cr-repack-002) · P1 · UNKNOWN · admin#1 → admin#2 · [Q17](../open-questions/README.md#q17)

**Given** admin#1 Repack manbasini tanlagan. Boshqa admin tayyorlangan client-print ni davom ettirmoqchi.

**When** admin#2 client-print/confirm yuboradi.

**Then** Biznes qarori ochiq (Q17). Tekshiriladigan kod natijasi — Tasdiqdagi egani port darajasida ham tekshirish kerak. Natija isbotlanmagan. Oldin va keyin obyekt, tarix va boshqa profil ko‘rinishini solishtirish kerak. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** UNKNOWN.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-REPACK-003

[CR-REPACK-003](../operations/07-rulon-kesish.md#cr-repack-003) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** rezka_master#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-REPACK-004

[CR-REPACK-004](../operations/07-rulon-kesish.md#cr-repack-004) · P1 · NOT_COVERED · admin#1 → homashyo_rezkachi#1

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** homashyo_rezkachi#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-REPACK-005

[CR-REPACK-005](../operations/07-rulon-kesish.md#cr-repack-005) · P1 · NOT_COVERED · admin#1 → tayyorlov_ishchisi#1

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** tayyorlov_ishchisi#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-REPACK-006

[CR-REPACK-006](../operations/07-rulon-kesish.md#cr-repack-006) · P1 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** aparatchi#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

### CR-REPACK-007

[CR-REPACK-007](../operations/07-rulon-kesish.md#cr-repack-007) · P1 · PARTIALLY_COVERED · admin#1 → admin#1 · [Q17](../open-questions/README.md#q17)

**Given** admin#1 Repack manbasini tanlagan. Oddiy AppState, test porti ulanmagan. Hujjat to‘g‘ri va D ning ruxsati bor.

**When** admin#1 Repack split yuboradi.

**Then** Biznes qarori ochiq (Q17). Tekshiriladigan kod natijasi — build_rezka_service faqat driver va EPC beradi. repack_store bo‘sh. 503 Service Unavailable handlerga qaytadi. Bu 403 emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Ulangan port bo‘lmasa draft, chop va submit yo‘q. HTTP 503 fixture bilan alohida tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.
