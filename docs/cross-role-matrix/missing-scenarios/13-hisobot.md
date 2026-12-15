# Hisobot bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-BOSREPORT-005

[CR-BOSREPORT-005](../operations/13-hisobot.md#cr-bosreport-005) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 ning bosma orderi bor. Shu apparatda boshqa ruxsatli xodim yoki boshqaruvchi.

**When** aparatchi#2 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Report muallifi yangi actor. Session worker bo‘yicha tenglik bu yo‘lda topilmadi. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOSREPORT-006

[CR-BOSREPORT-006](../operations/13-hisobot.md#cr-bosreport-006) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 ning bosma orderi bor. Shu apparatda boshqa ruxsatli xodim yoki boshqaruvchi.

**When** brigader#1 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Report muallifi yangi actor. Session worker bo‘yicha tenglik bu yo‘lda topilmadi. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOSREPORT-007

[CR-BOSREPORT-007](../operations/13-hisobot.md#cr-bosreport-007) · P0 · NOT_COVERED · aparatchi#1 → admin#1 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 ning bosma orderi bor. Shu apparatda boshqa ruxsatli xodim yoki boshqaruvchi.

**When** admin#1 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Report muallifi yangi actor. Session worker bo‘yicha tenglik bu yo‘lda topilmadi. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOSREPORT-008

[CR-BOSREPORT-008](../operations/13-hisobot.md#cr-bosreport-008) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning bosma orderi bor. R bosma hisobotini yuboradi.

**When** rezka_master#1 hisobot yuboradi.

**Then** R yo‘li va Cut doirasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-BOSREPORT-009

[CR-BOSREPORT-009](../operations/13-hisobot.md#cr-bosreport-009) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning bosma orderi bor. R bosma hisobotini yuboradi.

**When** rezka_master#1 hisobot yuboradi.

**Then** R yo‘li va Cut doirasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-BOSREPORT-010

[CR-BOSREPORT-010](../operations/13-hisobot.md#cr-bosreport-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ning bosma orderi bor. Reopen qilingan paused orderda o‘rtadagi shaxs astatka topshirdi.

**When** aparatchi#1 Reclose qiladi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Faqat waste va bo‘yoq qoldig‘i bilan legacy output o‘lchovini ajratish shart. PG da meter, kg yoki bobina bor hisobot reclose markerini olib tashlaydi. Faqat izoh yoki qaytimning o‘zi uni sarflamaydi. Boshqa Reclose shartlari qoladi. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOSREPORT-011

[CR-BOSREPORT-011](../operations/13-hisobot.md#cr-bosreport-011) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ning bosma orderi bor. Reopen qilingan paused orderda o‘rtadagi shaxs astatka topshirdi.

**When** aparatchi#1 Reclose qiladi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Faqat waste va bo‘yoq qoldig‘i bilan legacy output o‘lchovini ajratish shart. PG da meter, kg yoki bobina bor hisobot reclose markerini olib tashlaydi. Faqat izoh yoki qaytimning o‘zi uni sarflamaydi. Boshqa Reclose shartlari qoladi. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOSREPORT-012

[CR-BOSREPORT-012](../operations/13-hisobot.md#cr-bosreport-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning bosma orderi bor. R Bosma bo‘yicha hisobot bermoqchi.

**When** rezka_master#2 hisobot yuboradi.

**Then** Cut vakolati Bosma operatori vakolati emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-BOSREPORT-013

[CR-BOSREPORT-013](../operations/13-hisobot.md#cr-bosreport-013) · P0 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 ning bosma orderi bor. R Bosma bo‘yicha hisobot bermoqchi.

**When** rezka_master#1 hisobot yuboradi.

**Then** Cut vakolati Bosma operatori vakolati emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-BOSREPORT-014

[CR-BOSREPORT-014](../operations/13-hisobot.md#cr-bosreport-014) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 ning bosma orderi bor. Tanlangan uskuna Cut.

**When** admin#2 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruv roli noto‘g‘ri texnologiyadan Bosma hisoboti yarata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-BOSREPORT-015

[CR-BOSREPORT-015](../operations/13-hisobot.md#cr-bosreport-015) · P0 · NOT_COVERED · rezka_master#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 ning bosma orderi bor. Tanlangan uskuna Cut.

**When** admin#1 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruv roli noto‘g‘ri texnologiyadan Bosma hisoboti yarata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-001

[CR-LAMSHIFT-001](../operations/13-hisobot.md#cr-lamshift-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish, barcha layer bo‘yicha javob va joriy snapshot.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Zero output topshirish va to‘liq Finish talablari boshqa. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMSHIFT-002

[CR-LAMSHIFT-002](../operations/13-hisobot.md#cr-lamshift-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish yoki closing action, worker_ref boshqa.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qoldiqni hisoblab ko‘rishdan keyin ham queue_write dan oldin egalik sharti bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-003

[CR-LAMSHIFT-003](../operations/13-hisobot.md#cr-lamshift-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish yoki closing action, worker_ref boshqa.

**When** admin#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qoldiqni hisoblab ko‘rishdan keyin ham queue_write dan oldin egalik sharti bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-004

[CR-LAMSHIFT-004](../operations/13-hisobot.md#cr-lamshift-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish yoki closing action, worker_ref boshqa.

**When** brigader#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qoldiqni hisoblab ko‘rishdan keyin ham queue_write dan oldin egalik sharti bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-005

[CR-LAMSHIFT-005](../operations/13-hisobot.md#cr-lamshift-005) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Paused, Detached yoki Completed, Complete action emas, hali shift_closed yo‘q.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Faqat hisobot yo‘lida faol writer tengligi qo‘llanmaydi. DB o‘sha session va barcha source larni qayta tekshiradi. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMSHIFT-006

[CR-LAMSHIFT-006](../operations/13-hisobot.md#cr-lamshift-006) · P0 · NOT_COVERED · aparatchi#1 → admin#1 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Paused, Detached yoki Completed, Complete action emas, hali shift_closed yo‘q.

**When** admin#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Faqat hisobot yo‘lida faol writer tengligi qo‘llanmaydi. DB o‘sha session va barcha source larni qayta tekshiradi. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMSHIFT-007

[CR-LAMSHIFT-007](../operations/13-hisobot.md#cr-lamshift-007) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Paused, Detached yoki Completed, Complete action emas, hali shift_closed yo‘q.

**When** brigader#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Faqat hisobot yo‘lida faol writer tengligi qo‘llanmaydi. DB o‘sha session va barcha source larni qayta tekshiradi. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMSHIFT-008

[CR-LAMSHIFT-008](../operations/13-hisobot.md#cr-lamshift-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Qatlamlardan bittasi javobsiz yoki snapshot eskirgan.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qisman receipt, QR, pending waste yoki session o‘zgarishi bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-009

[CR-LAMSHIFT-009](../operations/13-hisobot.md#cr-lamshift-009) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Qatlamlardan bittasi javobsiz yoki snapshot eskirgan.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qisman receipt, QR, pending waste yoki session o‘zgarishi bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-010

[CR-LAMSHIFT-010](../operations/13-hisobot.md#cr-lamshift-010) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Rahbar muzlatishni boshlab bo‘ldi, yangi request.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — FreezeRequested yoki Frozen. Eski commitni o‘qish bundan alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-011

[CR-LAMSHIFT-011](../operations/13-hisobot.md#cr-lamshift-011) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Rahbar muzlatishni boshlab bo‘ldi, yangi request.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — FreezeRequested yoki Frozen. Eski commitni o‘qish bundan alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-012

[CR-LAMSHIFT-012](../operations/13-hisobot.md#cr-lamshift-012) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. O‘rtadagi xodim smenani qonuniy yopdi. Yangi request_id bilan o‘sha sessionga ikkinchi hisobot.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — lamination_astatka_shift_closed tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-013

[CR-LAMSHIFT-013](../operations/13-hisobot.md#cr-lamshift-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. O‘rtadagi xodim smenani qonuniy yopdi. Yangi request_id bilan o‘sha sessionga ikkinchi hisobot.

**When** aparatchi#3 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — lamination_astatka_shift_closed tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMSHIFT-014

[CR-LAMSHIFT-014](../operations/13-hisobot.md#cr-lamshift-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Saqlangan request_id va ayni actor. Javob tarmoqda yo‘qolgan.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Oldingi so‘rov tarkibi tengligi zarur. Mos bo‘lsa avvalgi receipt, boshqacha bo‘lsa rad. Takroriy material chiqarilmaydi. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMREPORT-003

[CR-LAMREPORT-003](../operations/13-hisobot.md#cr-lamreport-003) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Ayni apparat scope da boshqa shaxs.

**When** aparatchi#2 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Actor reportga yoziladi, ishning avvalgi egasi almashmaydi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMREPORT-004

[CR-LAMREPORT-004](../operations/13-hisobot.md#cr-lamreport-004) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Ayni apparat scope da boshqa shaxs.

**When** brigader#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Actor reportga yoziladi, ishning avvalgi egasi almashmaydi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMREPORT-005

[CR-LAMREPORT-005](../operations/13-hisobot.md#cr-lamreport-005) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Ayni apparat scope da boshqa shaxs.

**When** admin#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Actor reportga yoziladi, ishning avvalgi egasi almashmaydi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAMREPORT-006

[CR-LAMREPORT-006](../operations/13-hisobot.md#cr-lamreport-006) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Lak yo‘lida plyonka qoldig‘i noldan farqli.

**When** aparatchi#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Bu bosqich uchun plyonka miqdori mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMREPORT-007

[CR-LAMREPORT-007](../operations/13-hisobot.md#cr-lamreport-007) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Lak yo‘lida plyonka qoldig‘i noldan farqli.

**When** aparatchi#2 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Bu bosqich uchun plyonka miqdori mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LAMREPORT-008

[CR-LAMREPORT-008](../operations/13-hisobot.md#cr-lamreport-008) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Laminatsiya apparatidagi master so‘rovi.

**When** rezka_master#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — R Cut bilan chegaralangan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-LABELSET-003

[CR-LABELSET-003](../operations/13-hisobot.md#cr-labelset-003) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** brigader#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LABELSET-004

[CR-LABELSET-004](../operations/13-hisobot.md#cr-labelset-004) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** admin#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LABELSET-005

[CR-LABELSET-005](../operations/13-hisobot.md#cr-labelset-005) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** brigader#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LABELSET-006

[CR-LABELSET-006](../operations/13-hisobot.md#cr-labelset-006) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** brigader#2 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LABELSET-007

[CR-LABELSET-007](../operations/13-hisobot.md#cr-labelset-007) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** admin#2 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LABELSET-008

[CR-LABELSET-008](../operations/13-hisobot.md#cr-labelset-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ishlatgan laminatsiya siyosati saqlangan. Hisobot jarayonida WIP yoki plyonka yorlig‘i siyosati o‘zgardi.

**When** aparatchi#1 tegishli hisobotni yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Joriy bayroq bo‘yicha chop va mustaqil hisobot tekshiriladi. Hisobot saqlanadi. O‘chirilgan turdagi yorliq talab etilmaydi. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LABELSET-009

[CR-LABELSET-009](../operations/13-hisobot.md#cr-labelset-009) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 → aparatchi#2 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ishlatgan laminatsiya siyosati saqlangan. Hisobot jarayonida WIP yoki plyonka yorlig‘i siyosati o‘zgardi.

**When** aparatchi#2 tegishli hisobotni yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Joriy bayroq bo‘yicha chop va mustaqil hisobot tekshiriladi. Hisobot saqlanadi. O‘chirilgan turdagi yorliq talab etilmaydi. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-004

[CR-ARCHIVE-004](../operations/13-hisobot.md#cr-archive-004) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-005

[CR-ARCHIVE-005](../operations/13-hisobot.md#cr-archive-005) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-006

[CR-ARCHIVE-006](../operations/13-hisobot.md#cr-archive-006) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-007

[CR-ARCHIVE-007](../operations/13-hisobot.md#cr-archive-007) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** rezka_master#2 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-010

[CR-ARCHIVE-010](../operations/13-hisobot.md#cr-archive-010) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-011

[CR-ARCHIVE-011](../operations/13-hisobot.md#cr-archive-011) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** admin#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-012

[CR-ARCHIVE-012](../operations/13-hisobot.md#cr-archive-012) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-013

[CR-ARCHIVE-013](../operations/13-hisobot.md#cr-archive-013) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-014

[CR-ARCHIVE-014](../operations/13-hisobot.md#cr-archive-014) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#2 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-015

[CR-ARCHIVE-015](../operations/13-hisobot.md#cr-archive-015) · P1 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-016

[CR-ARCHIVE-016](../operations/13-hisobot.md#cr-archive-016) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** admin#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-017

[CR-ARCHIVE-017](../operations/13-hisobot.md#cr-archive-017) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. A2 yoki A1 da queue.read bor. Boshqa apparatdagi yopilgan order.

**When** aparatchi#2 closed-orders ni bevosita so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — closed-orders umumiy ro‘yxatida assignment filtri ko‘rinmadi. completed-orders esa filtrli. fully_completed_orders(200) natijasi. Alohida UI cheklovi endpointni o‘zgartirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-ARCHIVE-018

[CR-ARCHIVE-018](../operations/13-hisobot.md#cr-archive-018) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q31](../open-questions/README.md#q31)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. A2 yoki A1 da queue.read bor. Boshqa apparatdagi yopilgan order.

**When** aparatchi#1 closed-orders ni bevosita so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — closed-orders umumiy ro‘yxatida assignment filtri ko‘rinmadi. completed-orders esa filtrli. fully_completed_orders(200) natijasi. Alohida UI cheklovi endpointni o‘zgartirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-ARCHIVE-019

[CR-ARCHIVE-019](../operations/13-hisobot.md#cr-archive-019) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. R closed-orders umumiy arxivini so‘raydi.

**When** rezka_master#1 closed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — R uchun GET allowlistda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-ARCHIVE-020

[CR-ARCHIVE-020](../operations/13-hisobot.md#cr-archive-020) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. R closed-orders umumiy arxivini so‘raydi.

**When** rezka_master#1 closed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — R uchun GET allowlistda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-ARCHIVE-021

[CR-ARCHIVE-021](../operations/13-hisobot.md#cr-archive-021) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Fully completed order, tegishli queue.read va yopiq order ekrani.

**When** admin#2 closed-orders da orderni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruvchining yopiq order tarixi operatorning shaxsiy kunlik ro‘yxatidan alohida. Yaroqli scope va yakun bo‘lsa loglar va ijrochilar saqlangan holda ko‘rinadi. Hech bir hodisa qayta yozilmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-022

[CR-ARCHIVE-022](../operations/13-hisobot.md#cr-archive-022) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Fully completed order, tegishli queue.read va yopiq order ekrani.

**When** admin#1 closed-orders da orderni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruvchining yopiq order tarixi operatorning shaxsiy kunlik ro‘yxatidan alohida. Yaroqli scope va yakun bo‘lsa loglar va ijrochilar saqlangan holda ko‘rinadi. Hech bir hodisa qayta yozilmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-023

[CR-ARCHIVE-023](../operations/13-hisobot.md#cr-archive-023) · P1 · NOT_COVERED · admin#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-024

[CR-ARCHIVE-024](../operations/13-hisobot.md#cr-archive-024) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-025

[CR-ARCHIVE-025](../operations/13-hisobot.md#cr-archive-025) · P1 · NOT_COVERED · admin#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ARCHIVE-026

[CR-ARCHIVE-026](../operations/13-hisobot.md#cr-archive-026) · P1 · NOT_COVERED · brigader#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-001

[CR-IMAGE-001](../operations/13-hisobot.md#cr-image-001) · P1 · NOT_COVERED · admin#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** aparatchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-002

[CR-IMAGE-002](../operations/13-hisobot.md#cr-image-002) · P1 · NOT_COVERED · admin#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-003

[CR-IMAGE-003](../operations/13-hisobot.md#cr-image-003) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** brigader#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-004

[CR-IMAGE-004](../operations/13-hisobot.md#cr-image-004) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** admin#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-005

[CR-IMAGE-005](../operations/13-hisobot.md#cr-image-005) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** admin#2 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-006

[CR-IMAGE-006](../operations/13-hisobot.md#cr-image-006) · P1 · NOT_COVERED · admin#1 → tayyorlov_masteri#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** tayyorlov_masteri#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-007

[CR-IMAGE-007](../operations/13-hisobot.md#cr-image-007) · P1 · NOT_COVERED · admin#1 → material_taminotchi#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** material_taminotchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-008

[CR-IMAGE-008](../operations/13-hisobot.md#cr-image-008) · P1 · NOT_COVERED · admin#1 → qolipchi#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** qolipchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-009

[CR-IMAGE-009](../operations/13-hisobot.md#cr-image-009) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** aparatchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-010

[CR-IMAGE-010](../operations/13-hisobot.md#cr-image-010) · P1 · NOT_COVERED · brigader#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-011

[CR-IMAGE-011](../operations/13-hisobot.md#cr-image-011) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** brigader#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-012

[CR-IMAGE-012](../operations/13-hisobot.md#cr-image-012) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** brigader#2 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-013

[CR-IMAGE-013](../operations/13-hisobot.md#cr-image-013) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** admin#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-014

[CR-IMAGE-014](../operations/13-hisobot.md#cr-image-014) · P1 · NOT_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** tayyorlov_masteri#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-015

[CR-IMAGE-015](../operations/13-hisobot.md#cr-image-015) · P1 · NOT_COVERED · brigader#1 → material_taminotchi#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** material_taminotchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-016

[CR-IMAGE-016](../operations/13-hisobot.md#cr-image-016) · P1 · NOT_COVERED · brigader#1 → qolipchi#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** qolipchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-017

[CR-IMAGE-017](../operations/13-hisobot.md#cr-image-017) · P1 · NOT_COVERED · sales_manager#1 → aparatchi#1 · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** aparatchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-018

[CR-IMAGE-018](../operations/13-hisobot.md#cr-image-018) · P1 · NOT_COVERED · sales_manager#1 → rezka_master#1 · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-019

[CR-IMAGE-019](../operations/13-hisobot.md#cr-image-019) · P1 · NOT_COVERED · sales_manager#1 → tayyorlov_masteri#1 · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** tayyorlov_masteri#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-IMAGE-020

[CR-IMAGE-020](../operations/13-hisobot.md#cr-image-020) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 rasmni orderga ulagan. Order master Cut doirasidan tashqarida.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** require_order_scope majburiy. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-IMAGE-021

[CR-IMAGE-021](../operations/13-hisobot.md#cr-image-021) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 rasmni orderga ulagan. Order master Cut doirasidan tashqarida.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** require_order_scope majburiy. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-IMAGE-022

[CR-IMAGE-022](../operations/13-hisobot.md#cr-image-022) · P1 · NOT_COVERED · admin#1 → tayyorlov_ishchisi#1 · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. I uchun order-image/view routerdan o‘tmaydi.

**When** tayyorlov_ishchisi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Bichimga tegishli hujjat boshqa yo‘l orqali berilishi mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-IMAGE-023

[CR-IMAGE-023](../operations/13-hisobot.md#cr-image-023) · P1 · NOT_COVERED · brigader#1 → tayyorlov_ishchisi#1 · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Bor order tasvirining ID si ma’lum.

**When** tayyorlov_ishchisi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — I routerida admin production-maps/order-image/view yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.

### CR-IMAGE-024

[CR-IMAGE-024](../operations/13-hisobot.md#cr-image-024) · P1 · NOT_COVERED · sales_manager#1 → tayyorlov_ishchisi#1 · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Bor order tasvirining ID si ma’lum.

**When** tayyorlov_ishchisi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — I routerida admin production-maps/order-image/view yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, apparatus, davr, report muallifi, miqdor va tarix.
