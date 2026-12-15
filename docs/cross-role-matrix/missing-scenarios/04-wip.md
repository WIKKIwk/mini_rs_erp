# Wip bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-WIP-001

[CR-WIP-001](../operations/04-wip.md#cr-wip-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bir shaxs ikkala uskunaga biriktirilgan.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Ikkala bosqich actor bir xil bo‘lsa ham manba ajraladi. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda aparatchi#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-002

[CR-WIP-002](../operations/04-wip.md#cr-wip-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bosma yoki laminatsiyadan Cut ga yaroqli yo‘nalish.

**When** aparatchi#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Berilgan shartlarda ruxsat. Ishlab chiqaruvchi va qabul qiluvchi teng bo‘lishi shart emas. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda aparatchi#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-003

[CR-WIP-003](../operations/04-wip.md#cr-wip-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bosma yoki laminatsiyadan Cut ga yaroqli yo‘nalish.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Berilgan shartlarda ruxsat. Ishlab chiqaruvchi va qabul qiluvchi teng bo‘lishi shart emas. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda aparatchi#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-004

[CR-WIP-004](../operations/04-wip.md#cr-wip-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Rezka oraliq bosqich bo‘lsa va keyingi bosqich mos bo‘lsa. R qabul qilganda keyingi bosqich ham Cut.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Final mahsulotda bu o‘tish yo‘q. Takror apparatda stage_node_id muhim. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda rezka_master#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-005

[CR-WIP-005](../operations/04-wip.md#cr-wip-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Rezka oraliq bosqich bo‘lsa va keyingi bosqich mos bo‘lsa. R qabul qilganda keyingi bosqich ham Cut.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Final mahsulotda bu o‘tish yo‘q. Takror apparatda stage_node_id muhim. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda rezka_master#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-006

[CR-WIP-006](../operations/04-wip.md#cr-wip-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Rezka oraliq bosqich bo‘lsa va keyingi bosqich mos bo‘lsa. R qabul qilganda keyingi bosqich ham Cut.

**When** rezka_master#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Final mahsulotda bu o‘tish yo‘q. Takror apparatda stage_node_id muhim. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda rezka_master#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-009

[CR-WIP-009](../operations/04-wip.md#cr-wip-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-010

[CR-WIP-010](../operations/04-wip.md#cr-wip-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** aparatchi#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-011

[CR-WIP-011](../operations/04-wip.md#cr-wip-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-012

[CR-WIP-012](../operations/04-wip.md#cr-wip-012) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-013

[CR-WIP-013](../operations/04-wip.md#cr-wip-013) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-014

[CR-WIP-014](../operations/04-wip.md#cr-wip-014) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** rezka_master#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-WIP-016

[CR-WIP-016](../operations/04-wip.md#cr-wip-016) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Ikkita mos muqobil Cut va bitta QR. Ikkala shaxs raqobatchi.

**When** aparatchi#1 va rezka_master#1 ayni rulonni parallel Start qiladi.

**Then** Rolga qarab navbatni yutish kafolati yo‘q. Faqat bitta commit va bitta claim. Ikkinchisi qayta o‘qiydi. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1+R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-017

[CR-WIP-017](../operations/04-wip.md#cr-wip-017) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Ikkita mos muqobil Cut va bitta QR. Ikkala shaxs raqobatchi.

**When** rezka_master#1 va aparatchi#1 ayni rulonni parallel Start qiladi.

**Then** Rolga qarab navbatni yutish kafolati yo‘q. Faqat bitta commit va bitta claim. Ikkinchisi qayta o‘qiydi. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1+A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-018

[CR-WIP-018](../operations/04-wip.md#cr-wip-018) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Ikkita mos muqobil Cut va bitta QR. Ikkala shaxs raqobatchi.

**When** rezka_master#1 va rezka_master#2 ayni rulonni parallel Start qiladi.

**Then** Rolga qarab navbatni yutish kafolati yo‘q. Faqat bitta commit va bitta claim. Ikkinchisi qayta o‘qiydi. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1+R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-019

[CR-WIP-019](../operations/04-wip.md#cr-wip-019) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** rezka_master#1 kirimni qayta ishlab yangi WIP chiqaradi. aparatchi#1 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-020

[CR-WIP-020](../operations/04-wip.md#cr-wip-020) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** rezka_master#1 kirimni qayta ishlab yangi WIP chiqaradi. aparatchi#2 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-021

[CR-WIP-021](../operations/04-wip.md#cr-wip-021) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → rezka_master#1

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** aparatchi#2 kirimni qayta ishlab yangi WIP chiqaradi. rezka_master#1 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WIP-022

[CR-WIP-022](../operations/04-wip.md#cr-wip-022) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#2

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** aparatchi#1 kirimni qayta ishlab yangi WIP chiqaradi. rezka_master#2 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OPENING-001

[CR-OPENING-001](../operations/04-wip.md#cr-opening-001) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Faqat ruxsat etilgan keyingi bosqich, navbat kelgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Entry va source opening yo‘llari farqlanadi. Yaroqli kirim session bilan bog‘lanadi. Eski ishlab chiqaruvchi sifatida soxta ish va chiqish yaratilmaydi. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-002

[CR-OPENING-002](../operations/04-wip.md#cr-opening-002) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Faqat ruxsat etilgan keyingi bosqich, navbat kelgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Entry va source opening yo‘llari farqlanadi. Yaroqli kirim session bilan bog‘lanadi. Eski ishlab chiqaruvchi sifatida soxta ish va chiqish yaratilmaydi. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-003

[CR-OPENING-003](../operations/04-wip.md#cr-opening-003) · P0 · PARTIALLY_COVERED · admin#1 → rezka_master#1 · [F9](../inconsistencies/README.md#f9) · [Q11](../open-questions/README.md#q11)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. R uchun mos Cut. Aynan alohida POST opening-wip/lookup yo‘li.

**When** rezka_master#1 mos Cut kartasida Opening WIP nomzodlarini so‘raydi. Tekshiriladigan qadam POST lookup.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — GET ro‘yxati bilan POST lookupni aralashtirmaslik kerak. Middleware ushbu POSTni qabul qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-004

[CR-OPENING-004](../operations/04-wip.md#cr-opening-004) · P0 · PARTIALLY_COVERED · brigader#1 → rezka_master#1 · [F9](../inconsistencies/README.md#f9) · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. R uchun mos Cut. Aynan alohida POST opening-wip/lookup yo‘li.

**When** rezka_master#1 mos Cut kartasida Opening WIP nomzodlarini so‘raydi. Tekshiriladigan qadam POST lookup.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — GET ro‘yxati bilan POST lookupni aralashtirmaslik kerak. Middleware ushbu POSTni qabul qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-005

[CR-OPENING-005](../operations/04-wip.md#cr-opening-005) · P0 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-006

[CR-OPENING-006](../operations/04-wip.md#cr-opening-006) · P0 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** rezka_master#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-007

[CR-OPENING-007](../operations/04-wip.md#cr-opening-007) · P0 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-008

[CR-OPENING-008](../operations/04-wip.md#cr-opening-008) · P0 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** rezka_master#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OPENING-010

[CR-OPENING-010](../operations/04-wip.md#cr-opening-010) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q11](../open-questions/README.md#q11)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** admin#2 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OPENING-011

[CR-OPENING-011](../operations/04-wip.md#cr-opening-011) · P0 · NOT_COVERED · admin#1 → brigader#1 · [Q11](../open-questions/README.md#q11)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** brigader#1 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OPENING-012

[CR-OPENING-012](../operations/04-wip.md#cr-opening-012) · P0 · NOT_COVERED · brigader#1 → admin#1 · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** admin#1 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OPENING-013

[CR-OPENING-013](../operations/04-wip.md#cr-opening-013) · P0 · NOT_COVERED · brigader#1 → brigader#1 · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** brigader#1 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OPENING-014

[CR-OPENING-014](../operations/04-wip.md#cr-opening-014) · P0 · NOT_COVERED · brigader#1 → brigader#2 · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** brigader#2 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MERGE-002

[CR-MERGE-002](../operations/04-wip.md#cr-merge-002) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F2](../inconsistencies/README.md#f2)

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut’da eligible, sog‘lom kadr va mos order.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Claim va lineage alohida PG kvitansiyasidan farq qiladi. Sessiya va bosqich saqlanadi, yangi operator rezka_master#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa sessiya R1, birinchi claim R1.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MERGE-003

[CR-MERGE-003](../operations/04-wip.md#cr-merge-003) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** aparatchi#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator aparatchi#2. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** shart bajarilsa sessiya A2, birinchi claim A1.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MERGE-004

[CR-MERGE-004](../operations/04-wip.md#cr-merge-004) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator rezka_master#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa sessiya R1, birinchi claim A1.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MERGE-005

[CR-MERGE-005](../operations/04-wip.md#cr-merge-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q4](../open-questions/README.md#q4)

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator aparatchi#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa sessiya A1, birinchi claim R1.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MERGE-006

[CR-MERGE-006](../operations/04-wip.md#cr-merge-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q4](../open-questions/README.md#q4)

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** rezka_master#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator rezka_master#2. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** shart bajarilsa sessiya R2, birinchi claim R1.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MERGE-007

[CR-MERGE-007](../operations/04-wip.md#cr-merge-007) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-008

[CR-MERGE-008](../operations/04-wip.md#cr-merge-008) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** aparatchi#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-009

[CR-MERGE-009](../operations/04-wip.md#cr-merge-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-010

[CR-MERGE-010](../operations/04-wip.md#cr-merge-010) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-011

[CR-MERGE-011](../operations/04-wip.md#cr-merge-011) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-012

[CR-MERGE-012](../operations/04-wip.md#cr-merge-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** rezka_master#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-013

[CR-MERGE-013](../operations/04-wip.md#cr-merge-013) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Ikkinchi operator yangi Merge qilgan. Oldingi birinchi kvitansiya A1, sessiya rezka_master#1 da.

**When** aparatchi#1 birinchi kirimni qaytarishga urinadi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — aparatchi#1 session hamda avvalgi claimni birgalikda egallamagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-014

[CR-MERGE-014](../operations/04-wip.md#cr-merge-014) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Ikkinchi operator yangi Merge qilgan. Oldingi birinchi kvitansiya A1, sessiya aparatchi#2 da.

**When** aparatchi#1 birinchi kirimni qaytarishga urinadi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — aparatchi#1 session hamda avvalgi claimni birgalikda egallamagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-MERGE-015

[CR-MERGE-015](../operations/04-wip.md#cr-merge-015) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Ikkinchi operator yangi Merge qilgan. Oldingi birinchi kvitansiya A1, sessiya rezka_master#1 da.

**When** aparatchi#2 birinchi kirimni qaytarishga urinadi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — aparatchi#2 session hamda avvalgi claimni birgalikda egallamagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-SPLICEBACK-001

[CR-SPLICEBACK-001](../operations/04-wip.md#cr-spliceback-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. Keyin qo‘shilgan rulonga output yozilmagan.

**When** aparatchi#1 eng so‘nggi inputni qaytaradi.

**Then** Berilgan shartlarda ruxsat. Oldingi ishning chiqishi yangi rulonning fizik sarfi hisoblanmaydi. So‘nggi inputning before holati qaytadi. Oldingi link yana InUse bo‘ladi. Session tarkibi, audit va skan tarixi yangilanadi. Yangi QR orqali Merge yoki normal ishlab chiqarish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi kirim va sessiya daliliga bog‘liq.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-SPLICEBACK-002

[CR-SPLICEBACK-002](../operations/04-wip.md#cr-spliceback-002) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** aparatchi#2 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-SPLICEBACK-003

[CR-SPLICEBACK-003](../operations/04-wip.md#cr-spliceback-003) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** rezka_master#1 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-SPLICEBACK-004

[CR-SPLICEBACK-004](../operations/04-wip.md#cr-spliceback-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** aparatchi#1 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-SPLICEBACK-005

[CR-SPLICEBACK-005](../operations/04-wip.md#cr-spliceback-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** rezka_master#2 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-SPLICEBACK-006

[CR-SPLICEBACK-006](../operations/04-wip.md#cr-spliceback-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. Master keyingi rulonni olib, o‘sha rulonni qaytarmoqchi.

**When** rezka_master#1 eng so‘nggi inputni qaytaradi.

**Then** Biznes qarori ochiq (Q3). Tekshiriladigan kod natijasi — Kvitansiya olinmagan. Oldingi inputni tiklashga dalil yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-001

[CR-REMAINDER-001](../operations/04-wip.md#cr-remainder-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Bosma ishlab chiqaruvchi A1, laminatsiya ijrochisi A2.

**When** aparatchi#2 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rulon qoldig‘ida lineage manbaga qaytadi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-002

[CR-REMAINDER-002](../operations/04-wip.md#cr-remainder-002) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Ikkala apparat biriktirilgan, yagona shaxs.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Revision, qolgan miqdor va apparat bo‘yicha tekshirish kerak. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-003

[CR-REMAINDER-003](../operations/04-wip.md#cr-remainder-003) · P0 · NOT_COVERED · material_taminotchi#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** material_taminotchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish P1 · **Keyin** shart bajarilsa asl partiya yoki ish P1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-004

[CR-REMAINDER-004](../operations/04-wip.md#cr-remainder-004) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** tayyorlov_masteri#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish T1 · **Keyin** shart bajarilsa asl partiya yoki ish T1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-005

[CR-REMAINDER-005](../operations/04-wip.md#cr-remainder-005) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** admin#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish D1 · **Keyin** shart bajarilsa asl partiya yoki ish D1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-006

[CR-REMAINDER-006](../operations/04-wip.md#cr-remainder-006) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish G1 · **Keyin** shart bajarilsa asl partiya yoki ish G1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-007

[CR-REMAINDER-007](../operations/04-wip.md#cr-remainder-007) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Ishlab chiqaruvchi A1, laminator A2, yana bir vakolatli xodim qoldiqni rasmiylashtirmoqchi.

**When** aparatchi#3 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Manba egaligi va apparat tekshiruvi bor. Boshqa smena xodimi rasmiylashtirishi biznesda aniqlashtiriladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A3 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-008

[CR-REMAINDER-008](../operations/04-wip.md#cr-remainder-008) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Ishlab chiqaruvchi A1, laminator A2, yana bir vakolatli xodim qoldiqni rasmiylashtirmoqchi.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Manba egaligi va apparat tekshiruvi bor. Boshqa smena xodimi rasmiylashtirishi biznesda aniqlashtiriladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REMAINDER-009

[CR-REMAINDER-009](../operations/04-wip.md#cr-remainder-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. R laminatsiyadagi qoldiqni boshqaradi.

**When** rezka_master#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Apparat va endpoint doirasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-010

[CR-REMAINDER-010](../operations/04-wip.md#cr-remainder-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. A2 originalni avval qoldiq sifatida chiqargan.

**When** aparatchi#2 original ota rulonni qayta band qiladi.

**Then** Eski QR yangi qoldiqning o‘rnini bosa olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-011

[CR-REMAINDER-011](../operations/04-wip.md#cr-remainder-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** rezka_master#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-012

[CR-REMAINDER-012](../operations/04-wip.md#cr-remainder-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** rezka_master#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-013

[CR-REMAINDER-013](../operations/04-wip.md#cr-remainder-013) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** rezka_master#2 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REMAINDER-014

[CR-REMAINDER-014](../operations/04-wip.md#cr-remainder-014) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-002

[CR-CORRECT-002](../operations/04-wip.md#cr-correct-002) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. O‘z Cut outputi.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — O‘ziniki bo‘lgan Waiting batch uchun UI va core mos. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-004

[CR-CORRECT-004](../operations/04-wip.md#cr-correct-004) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-005

[CR-CORRECT-005](../operations/04-wip.md#cr-correct-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-006

[CR-CORRECT-006](../operations/04-wip.md#cr-correct-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** rezka_master#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-007

[CR-CORRECT-007](../operations/04-wip.md#cr-correct-007) · P0 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** admin#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-008

[CR-CORRECT-008](../operations/04-wip.md#cr-correct-008) · P0 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** brigader#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-009

[CR-CORRECT-009](../operations/04-wip.md#cr-correct-009) · P0 · NOT_COVERED · rezka_master#1 → admin#1

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** admin#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-010

[CR-CORRECT-010](../operations/04-wip.md#cr-correct-010) · P0 · NOT_COVERED · rezka_master#1 → brigader#1

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** brigader#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-012

[CR-CORRECT-012](../operations/04-wip.md#cr-correct-012) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-013

[CR-CORRECT-013](../operations/04-wip.md#cr-correct-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** aparatchi#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-014

[CR-CORRECT-014](../operations/04-wip.md#cr-correct-014) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-015

[CR-CORRECT-015](../operations/04-wip.md#cr-correct-015) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-016

[CR-CORRECT-016](../operations/04-wip.md#cr-correct-016) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-017

[CR-CORRECT-017](../operations/04-wip.md#cr-correct-017) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** rezka_master#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-018

[CR-CORRECT-018](../operations/04-wip.md#cr-correct-018) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. A1 Waiting chiqargan. aparatchi#2 o‘sha inputni skanerlab band qilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** History egasi ham InUse batchni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-019

[CR-CORRECT-019](../operations/04-wip.md#cr-correct-019) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. A1 Waiting chiqargan. rezka_master#1 o‘sha inputni skanerlab band qilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** History egasi ham InUse batchni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-CORRECT-020

[CR-CORRECT-020](../operations/04-wip.md#cr-correct-020) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q12](../open-questions/README.md#q12)

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Ikki xil role bir xil refga ega sinov profili.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — V2 R uchun ref, ERP ham ref va worker tarixi orqali baholaydi. Real katalogda IDlar kesishishi tasdiqlanmadi. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CORRECT-021

[CR-CORRECT-021](../operations/04-wip.md#cr-correct-021) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q12](../open-questions/README.md#q12)

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Ikki xil role bir xil refga ega sinov profili.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — V2 R uchun ref, ERP ham ref va worker tarixi orqali baholaydi. Real katalogda IDlar kesishishi tasdiqlanmadi. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-001

[CR-BOOT-001](../operations/04-wip.md#cr-boot-001) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-002

[CR-BOOT-002](../operations/04-wip.md#cr-boot-002) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#2 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-003

[CR-BOOT-003](../operations/04-wip.md#cr-boot-003) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-004

[CR-BOOT-004](../operations/04-wip.md#cr-boot-004) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-005

[CR-BOOT-005](../operations/04-wip.md#cr-boot-005) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-006

[CR-BOOT-006](../operations/04-wip.md#cr-boot-006) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#2 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-007

[CR-BOOT-007](../operations/04-wip.md#cr-boot-007) · P1 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-008

[CR-BOOT-008](../operations/04-wip.md#cr-boot-008) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-009

[CR-BOOT-009](../operations/04-wip.md#cr-boot-009) · P1 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-010

[CR-BOOT-010](../operations/04-wip.md#cr-boot-010) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BOOT-011

[CR-BOOT-011](../operations/04-wip.md#cr-boot-011) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning orderi va fizik QR bor. So‘rov davomida sessiya yoki apparat vakolati bekor qilindi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** To‘plam discard qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-BOOT-012

[CR-BOOT-012](../operations/04-wip.md#cr-boot-012) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning orderi va fizik QR bor. Operator uskunasi doirasida bo‘lmagan order yoki so‘ralgan apparat doiradan tashqari.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Aniq sabab — so‘ralgan uskunaga biriktirish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-BOOT-013

[CR-BOOT-013](../operations/04-wip.md#cr-boot-013) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning orderi va fizik QR bor. Operator uskunasi doirasida bo‘lmagan order yoki so‘ralgan apparat doiradan tashqari.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Aniq sabab — so‘ralgan uskunaga biriktirish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-002

[CR-VOID-002](../operations/04-wip.md#cr-void-002) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** admin#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-003

[CR-VOID-003](../operations/04-wip.md#cr-void-003) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q41](../open-questions/README.md#q41)

**Given** admin#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** admin#2 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-004

[CR-VOID-004](../operations/04-wip.md#cr-void-004) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-005

[CR-VOID-005](../operations/04-wip.md#cr-void-005) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-006

[CR-VOID-006](../operations/04-wip.md#cr-void-006) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** brigader#2 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-007

[CR-VOID-007](../operations/04-wip.md#cr-void-007) · P1 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** aparatchi#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-008

[CR-VOID-008](../operations/04-wip.md#cr-void-008) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** rezka_master#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-009

[CR-VOID-009](../operations/04-wip.md#cr-void-009) · P1 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** aparatchi#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-010

[CR-VOID-010](../operations/04-wip.md#cr-void-010) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** rezka_master#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-011

[CR-VOID-011](../operations/04-wip.md#cr-void-011) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 → admin#1

**Given** admin#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-012

[CR-VOID-012](../operations/04-wip.md#cr-void-012) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 → admin#2

**Given** admin#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** admin#2 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-013

[CR-VOID-013](../operations/04-wip.md#cr-void-013) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 → brigader#1

**Given** admin#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-014

[CR-VOID-014](../operations/04-wip.md#cr-void-014) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 → admin#1

**Given** brigader#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-015

[CR-VOID-015](../operations/04-wip.md#cr-void-015) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 → brigader#1

**Given** brigader#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-016

[CR-VOID-016](../operations/04-wip.md#cr-void-016) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 → brigader#2

**Given** brigader#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** brigader#2 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-017

[CR-VOID-017](../operations/04-wip.md#cr-void-017) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 yaratgan opening batch bor. Operator yaratmagan boshlang‘ich WIPni ko‘rgan.

**When** aparatchi#1 batch_id bilan DELETE qiladi.

**Then** Ko‘rish void vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-018

[CR-VOID-018](../operations/04-wip.md#cr-void-018) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 yaratgan opening batch bor. Operator yaratmagan boshlang‘ich WIPni ko‘rgan.

**When** aparatchi#2 batch_id bilan DELETE qiladi.

**Then** Ko‘rish void vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-VOID-019

[CR-VOID-019](../operations/04-wip.md#cr-void-019) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 yaratgan opening batch bor. Operator yaratmagan boshlang‘ich WIPni ko‘rgan.

**When** rezka_master#1 batch_id bilan DELETE qiladi.

**Then** Ko‘rish void vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-001

[CR-PASSPORT-001](../operations/04-wip.md#cr-passport-001) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** aparatchi#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-002

[CR-PASSPORT-002](../operations/04-wip.md#cr-passport-002) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** aparatchi#2 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-003

[CR-PASSPORT-003](../operations/04-wip.md#cr-passport-003) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** rezka_master#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-004

[CR-PASSPORT-004](../operations/04-wip.md#cr-passport-004) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** aparatchi#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-005

[CR-PASSPORT-005](../operations/04-wip.md#cr-passport-005) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** rezka_master#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-006

[CR-PASSPORT-006](../operations/04-wip.md#cr-passport-006) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** rezka_master#2 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-007

[CR-PASSPORT-007](../operations/04-wip.md#cr-passport-007) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** admin#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-008

[CR-PASSPORT-008](../operations/04-wip.md#cr-passport-008) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** brigader#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-009

[CR-PASSPORT-009](../operations/04-wip.md#cr-passport-009) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** admin#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-010

[CR-PASSPORT-010](../operations/04-wip.md#cr-passport-010) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** brigader#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-011

[CR-PASSPORT-011](../operations/04-wip.md#cr-passport-011) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Kiritilgan order boshqa, skan qilingan batch R uchun yopiq orderda.

**When** rezka_master#1 scoped progress-qr/lookup qiladi.

**Then** Target Cut berilgani o‘zga order scope bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-012

[CR-PASSPORT-012](../operations/04-wip.md#cr-passport-012) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Kiritilgan order boshqa, skan qilingan batch R uchun yopiq orderda.

**When** rezka_master#2 scoped progress-qr/lookup qiladi.

**Then** Target Cut berilgani o‘zga order scope bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-013

[CR-PASSPORT-013](../operations/04-wip.md#cr-passport-013) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** aparatchi#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-014

[CR-PASSPORT-014](../operations/04-wip.md#cr-passport-014) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** aparatchi#2 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-015

[CR-PASSPORT-015](../operations/04-wip.md#cr-passport-015) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** rezka_master#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-016

[CR-PASSPORT-016](../operations/04-wip.md#cr-passport-016) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** aparatchi#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-017

[CR-PASSPORT-017](../operations/04-wip.md#cr-passport-017) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** rezka_master#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-018

[CR-PASSPORT-018](../operations/04-wip.md#cr-passport-018) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** rezka_master#2 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-PASSPORT-019

[CR-PASSPORT-019](../operations/04-wip.md#cr-passport-019) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. A2 Merge qilgan.

**When** aparatchi#3 birinchi QR orqali history so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Parent bir nechta bo‘lsa ham haqiqiy avlodlar va barcha saqlangan bog‘lanishlar ajratiladi. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A3 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PASSPORT-020

[CR-PASSPORT-020](../operations/04-wip.md#cr-passport-020) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. A2 Merge qilgan.

**When** aparatchi#1 birinchi QR orqali history so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Parent bir nechta bo‘lsa ham haqiqiy avlodlar va barcha saqlangan bog‘lanishlar ajratiladi. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-001

[CR-REPRINT-001](../operations/04-wip.md#cr-reprint-001) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Printer opsiyalari va batch yaroqli.

**When** aparatchi#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarmoqqa uzatish hamda jismoniy chopni ajratish kerak. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-002

[CR-REPRINT-002](../operations/04-wip.md#cr-reprint-002) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Printer opsiyalari va batch yaroqli.

**When** rezka_master#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarmoqqa uzatish hamda jismoniy chopni ajratish kerak. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-003

[CR-REPRINT-003](../operations/04-wip.md#cr-reprint-003) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Non-training, ikkinchi aparatchiga tegishli boshqa apparat.

**When** aparatchi#2 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — principal_can_reprint_progress_batch A uchun ref yoki assignment bilan cheklanmagan. Correct alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REPRINT-004

[CR-REPRINT-004](../operations/04-wip.md#cr-reprint-004) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Non-training, ikkinchi aparatchiga tegishli boshqa apparat.

**When** aparatchi#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — principal_can_reprint_progress_batch A uchun ref yoki assignment bilan cheklanmagan. Correct alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REPRINT-005

[CR-REPRINT-005](../operations/04-wip.md#cr-reprint-005) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Master jamoa batchini tanlaydi.

**When** rezka_master#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Tekshiruv ishlab chiqargan apparatga bog‘liq, hozir turgan joyga emas. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-006

[CR-REPRINT-006](../operations/04-wip.md#cr-reprint-006) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Master jamoa batchini tanlaydi.

**When** rezka_master#2 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Tekshiruv ishlab chiqargan apparatga bog‘liq, hozir turgan joyga emas. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-007

[CR-REPRINT-007](../operations/04-wip.md#cr-reprint-007) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Bosmada yaratilgan, hozir Cut da turgan WIP.

**When** rezka_master#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Master uchun batch.apparatus Cut emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-REPRINT-008

[CR-REPRINT-008](../operations/04-wip.md#cr-reprint-008) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** admin#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-009

[CR-REPRINT-009](../operations/04-wip.md#cr-reprint-009) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** brigader#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-010

[CR-REPRINT-010](../operations/04-wip.md#cr-reprint-010) · P1 · NOT_COVERED · aparatchi#1 → werka#1 · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** werka#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** W1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-011

[CR-REPRINT-011](../operations/04-wip.md#cr-reprint-011) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** admin#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-012

[CR-REPRINT-012](../operations/04-wip.md#cr-reprint-012) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** brigader#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REPRINT-013

[CR-REPRINT-013](../operations/04-wip.md#cr-reprint-013) · P1 · NOT_COVERED · rezka_master#1 → werka#1 · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** werka#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** W1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DAILY-004

[CR-DAILY-004](../operations/04-wip.md#cr-daily-004) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Producer Cut va kun oralig‘i mos.

**When** rezka_master#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — R tarixida ishlab chiqaruvchi apparat bo‘yicha filtr qo‘llanadi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-DAILY-005

[CR-DAILY-005](../operations/04-wip.md#cr-daily-005) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Producer Cut va kun oralig‘i mos.

**When** rezka_master#2 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — R tarixida ishlab chiqaruvchi apparat bo‘yicha filtr qo‘llanadi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-DAILY-006

[CR-DAILY-006](../operations/04-wip.md#cr-daily-006) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. A1 master yoki jamoa kunlik hisobotini so‘raydi.

**When** aparatchi#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Shaxsiy kunni team endpoint parametri bilan jamoaga o‘zgartirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-DAILY-007

[CR-DAILY-007](../operations/04-wip.md#cr-daily-007) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** admin#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-DAILY-008

[CR-DAILY-008](../operations/04-wip.md#cr-daily-008) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** brigader#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-DAILY-009

[CR-DAILY-009](../operations/04-wip.md#cr-daily-009) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** admin#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-DAILY-010

[CR-DAILY-010](../operations/04-wip.md#cr-daily-010) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** brigader#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-001

[CR-OUTPUT-001](../operations/04-wip.md#cr-output-001) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. To‘g‘ri stage_node_id va apparatus.

**When** D1 stage-participants oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Role va ref bo‘yicha shaxslar ajratiladi. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-002

[CR-OUTPUT-002](../operations/04-wip.md#cr-output-002) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. To‘g‘ri stage_node_id va apparatus.

**When** D1 stage-participants oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Role va ref bo‘yicha shaxslar ajratiladi. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-003

[CR-OUTPUT-003](../operations/04-wip.md#cr-output-003) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** brigader#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-004

[CR-OUTPUT-004](../operations/04-wip.md#cr-output-004) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** aparatchi#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-005

[CR-OUTPUT-005](../operations/04-wip.md#cr-output-005) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** aparatchi#2 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-006

[CR-OUTPUT-006](../operations/04-wip.md#cr-output-006) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** rezka_master#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-007

[CR-OUTPUT-007](../operations/04-wip.md#cr-output-007) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** brigader#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-008

[CR-OUTPUT-008](../operations/04-wip.md#cr-output-008) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** aparatchi#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-009

[CR-OUTPUT-009](../operations/04-wip.md#cr-output-009) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** rezka_master#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-010

[CR-OUTPUT-010](../operations/04-wip.md#cr-output-010) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** rezka_master#2 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-011

[CR-OUTPUT-011](../operations/04-wip.md#cr-output-011) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** aparatchi#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-012

[CR-OUTPUT-012](../operations/04-wip.md#cr-output-012) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** aparatchi#2 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-013

[CR-OUTPUT-013](../operations/04-wip.md#cr-output-013) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** rezka_master#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-014

[CR-OUTPUT-014](../operations/04-wip.md#cr-output-014) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** admin#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-015

[CR-OUTPUT-015](../operations/04-wip.md#cr-output-015) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** brigader#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-016

[CR-OUTPUT-016](../operations/04-wip.md#cr-output-016) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** aparatchi#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-017

[CR-OUTPUT-017](../operations/04-wip.md#cr-output-017) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** rezka_master#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-018

[CR-OUTPUT-018](../operations/04-wip.md#cr-output-018) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** rezka_master#2 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-019

[CR-OUTPUT-019](../operations/04-wip.md#cr-output-019) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** admin#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-020

[CR-OUTPUT-020](../operations/04-wip.md#cr-output-020) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** brigader#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-OUTPUT-021

[CR-OUTPUT-021](../operations/04-wip.md#cr-output-021) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** admin#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-022

[CR-OUTPUT-022](../operations/04-wip.md#cr-output-022) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** brigader#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-023

[CR-OUTPUT-023](../operations/04-wip.md#cr-output-023) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** admin#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

### CR-OUTPUT-024

[CR-OUTPUT-024](../operations/04-wip.md#cr-output-024) · P1 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** brigader#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**Qayta o‘qish** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.
