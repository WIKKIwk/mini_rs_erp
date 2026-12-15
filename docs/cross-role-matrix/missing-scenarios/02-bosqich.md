# Bosqich bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-FREEZE-001

[CR-FREEZE-001](../operations/02-bosqich.md#cr-freeze-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Bosqich uchun admin so‘rov yuborgan.

**When** admin#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Scope va boshqa sog‘lom bosqichlar mustaqil. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-003

[CR-FREEZE-003](../operations/02-bosqich.md#cr-freeze-003) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-004

[CR-FREEZE-004](../operations/02-bosqich.md#cr-freeze-004) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. aparatchi#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-005

[CR-FREEZE-005](../operations/02-bosqich.md#cr-freeze-005) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-006

[CR-FREEZE-006](../operations/02-bosqich.md#cr-freeze-006) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. rezka_master#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-007

[CR-FREEZE-007](../operations/02-bosqich.md#cr-freeze-007) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** admin#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-008

[CR-FREEZE-008](../operations/02-bosqich.md#cr-freeze-008) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** admin#1 freeze yuboradi. rezka_master#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-009

[CR-FREEZE-009](../operations/02-bosqich.md#cr-freeze-009) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → rezka_master#1 · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** brigader#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-010

[CR-FREEZE-010](../operations/02-bosqich.md#cr-freeze-010) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → rezka_master#1 · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** admin#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-011

[CR-FREEZE-011](../operations/02-bosqich.md#cr-freeze-011) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → aparatchi#1 · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** admin#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-012

[CR-FREEZE-012](../operations/02-bosqich.md#cr-freeze-012) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → aparatchi#1 · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** brigader#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-013

[CR-FREEZE-013](../operations/02-bosqich.md#cr-freeze-013) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-014

[CR-FREEZE-014](../operations/02-bosqich.md#cr-freeze-014) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-015

[CR-FREEZE-015](../operations/02-bosqich.md#cr-freeze-015) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-016

[CR-FREEZE-016](../operations/02-bosqich.md#cr-freeze-016) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-017

[CR-FREEZE-017](../operations/02-bosqich.md#cr-freeze-017) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-018

[CR-FREEZE-018](../operations/02-bosqich.md#cr-freeze-018) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-019

[CR-FREEZE-019](../operations/02-bosqich.md#cr-freeze-019) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-020

[CR-FREEZE-020](../operations/02-bosqich.md#cr-freeze-020) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-021

[CR-FREEZE-021](../operations/02-bosqich.md#cr-freeze-021) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-022

[CR-FREEZE-022](../operations/02-bosqich.md#cr-freeze-022) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-023

[CR-FREEZE-023](../operations/02-bosqich.md#cr-freeze-023) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-024

[CR-FREEZE-024](../operations/02-bosqich.md#cr-freeze-024) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-025

[CR-FREEZE-025](../operations/02-bosqich.md#cr-freeze-025) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Takrorlangan apparatning boshqa occurrence identifikatori ishlatilgan.

**When** D1 aniq bo‘lmagan yoki boshqa tugunga tegishli muzlatish yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqa stage muzlatilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-026

[CR-FREEZE-026](../operations/02-bosqich.md#cr-freeze-026) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Ishchi o‘z uchastkasida muammoni izohlaydi, admin so‘rovi yo‘q.

**When** aparatchi#1 freeze_with_issue bilan muammoni xabar qiladi.

**Then** Berilgan shartlarda ruxsat. Issue sababli stop alohida. Muammoli bosqich frozen, hodisa actor bilan. Qolgan sog‘lom bosqich saqlanadi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-027

[CR-FREEZE-027](../operations/02-bosqich.md#cr-freeze-027) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Ishchi o‘z uchastkasida muammoni izohlaydi, admin so‘rovi yo‘q.

**When** rezka_master#1 freeze_with_issue bilan muammoni xabar qiladi.

**Then** Berilgan shartlarda ruxsat. Issue sababli stop alohida. Muammoli bosqich frozen, hodisa actor bilan. Qolgan sog‘lom bosqich saqlanadi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-028

[CR-FREEZE-028](../operations/02-bosqich.md#cr-freeze-028) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Ikki stage ishlayapti, bitta global so‘rov.

**When** D1 global freeze qiladi, A1 ikkala stage’ni navbat bilan to‘xtatadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir stage javobi yetarli emas. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-FREEZE-029

[CR-FREEZE-029](../operations/02-bosqich.md#cr-freeze-029) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** aparatchi#2 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa aparatchi#2, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** shart bajarilsa avvalgi ish A1, stop actor A2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-FREEZE-030

[CR-FREEZE-030](../operations/02-bosqich.md#cr-freeze-030) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** rezka_master#1 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa rezka_master#1, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa avvalgi ish A1, stop actor R1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-FREEZE-031

[CR-FREEZE-031](../operations/02-bosqich.md#cr-freeze-031) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** aparatchi#1 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa aparatchi#1, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa avvalgi ish R1, stop actor A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-FREEZE-032

[CR-FREEZE-032](../operations/02-bosqich.md#cr-freeze-032) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** rezka_master#2 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa rezka_master#2, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** shart bajarilsa avvalgi ish R1, stop actor R2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNFREEZE-001

[CR-UNFREEZE-001](../operations/02-bosqich.md#cr-unfreeze-001) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Global va stage hold birga bo‘lgan.

**When** admin#1 unfreeze qiladi.

**Then** Berilgan shartlarda ruxsat. Bitta holdni yechish boshqasini ochmaydi. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-002

[CR-UNFREEZE-002](../operations/02-bosqich.md#cr-unfreeze-002) · P0 · NOT_COVERED · brigader#1 → brigader#1 · [Q5](../open-questions/README.md#q5)

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** brigader#1 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-003

[CR-UNFREEZE-003](../operations/02-bosqich.md#cr-unfreeze-003) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q5](../open-questions/README.md#q5)

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** admin#2 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-004

[CR-UNFREEZE-004](../operations/02-bosqich.md#cr-unfreeze-004) · P0 · NOT_COVERED · brigader#1 → brigader#2 · [Q5](../open-questions/README.md#q5)

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** brigader#2 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-005

[CR-UNFREEZE-005](../operations/02-bosqich.md#cr-unfreeze-005) · P0 · NOT_COVERED · admin#1 → brigader#1 · [Q5](../open-questions/README.md#q5)

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** brigader#1 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-006

[CR-UNFREEZE-006](../operations/02-bosqich.md#cr-unfreeze-006) · P0 · NOT_COVERED · brigader#1 → admin#1 · [Q5](../open-questions/README.md#q5)

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** admin#1 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-007

[CR-UNFREEZE-007](../operations/02-bosqich.md#cr-unfreeze-007) · P0 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** aparatchi#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-008

[CR-UNFREEZE-008](../operations/02-bosqich.md#cr-unfreeze-008) · P0 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** rezka_master#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-009

[CR-UNFREEZE-009](../operations/02-bosqich.md#cr-unfreeze-009) · P0 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** aparatchi#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-010

[CR-UNFREEZE-010](../operations/02-bosqich.md#cr-unfreeze-010) · P0 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** rezka_master#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-011

[CR-UNFREEZE-011](../operations/02-bosqich.md#cr-unfreeze-011) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-012

[CR-UNFREEZE-012](../operations/02-bosqich.md#cr-unfreeze-012) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. aparatchi#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-013

[CR-UNFREEZE-013](../operations/02-bosqich.md#cr-unfreeze-013) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-014

[CR-UNFREEZE-014](../operations/02-bosqich.md#cr-unfreeze-014) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-015

[CR-UNFREEZE-015](../operations/02-bosqich.md#cr-unfreeze-015) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. aparatchi#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-016

[CR-UNFREEZE-016](../operations/02-bosqich.md#cr-unfreeze-016) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-017

[CR-UNFREEZE-017](../operations/02-bosqich.md#cr-unfreeze-017) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-018

[CR-UNFREEZE-018](../operations/02-bosqich.md#cr-unfreeze-018) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-019

[CR-UNFREEZE-019](../operations/02-bosqich.md#cr-unfreeze-019) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. rezka_master#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-020

[CR-UNFREEZE-020](../operations/02-bosqich.md#cr-unfreeze-020) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-021

[CR-UNFREEZE-021](../operations/02-bosqich.md#cr-unfreeze-021) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-UNFREEZE-022

[CR-UNFREEZE-022](../operations/02-bosqich.md#cr-unfreeze-022) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. rezka_master#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-002

[CR-APPROVE-002](../operations/02-bosqich.md#cr-approve-002) · P0 · NOT_COVERED · rezka_master#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Aktiv ish va yaroqli so‘rov.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. admin#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqaruvchi actor alohida saqlanadi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-003

[CR-APPROVE-003](../operations/02-bosqich.md#cr-approve-003) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Aktiv ish va yaroqli so‘rov.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. brigader#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqaruvchi actor alohida saqlanadi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-004

[CR-APPROVE-004](../operations/02-bosqich.md#cr-approve-004) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Aktiv ish va yaroqli so‘rov.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. brigader#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqaruvchi actor alohida saqlanadi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-006

[CR-APPROVE-006](../operations/02-bosqich.md#cr-approve-006) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Rad qarori beriladi.

**When** brigader#1 so‘rovga rejected qarori beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Rejection yozuvi worker_ref bo‘yicha ketadi. Ish in_progress qoladi. Qabul qiluvchini hamkasb bilan almashtirmaslik kerak. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-007

[CR-APPROVE-007](../operations/02-bosqich.md#cr-approve-007) · P0 · NOT_COVERED · rezka_master#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Rad qarori beriladi.

**When** admin#1 so‘rovga rejected qarori beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Rejection yozuvi worker_ref bo‘yicha ketadi. Ish in_progress qoladi. Qabul qiluvchini hamkasb bilan almashtirmaslik kerak. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-008

[CR-APPROVE-008](../operations/02-bosqich.md#cr-approve-008) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Rad qarori beriladi.

**When** brigader#1 so‘rovga rejected qarori beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Rejection yozuvi worker_ref bo‘yicha ketadi. Ish in_progress qoladi. Qabul qiluvchini hamkasb bilan almashtirmaslik kerak. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-009

[CR-APPROVE-009](../operations/02-bosqich.md#cr-approve-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. aparatchi#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-010

[CR-APPROVE-010](../operations/02-bosqich.md#cr-approve-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. aparatchi#2 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-011

[CR-APPROVE-011](../operations/02-bosqich.md#cr-approve-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. rezka_master#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-012

[CR-APPROVE-012](../operations/02-bosqich.md#cr-approve-012) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. aparatchi#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-013

[CR-APPROVE-013](../operations/02-bosqich.md#cr-approve-013) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. rezka_master#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-014

[CR-APPROVE-014](../operations/02-bosqich.md#cr-approve-014) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. rezka_master#2 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-015

[CR-APPROVE-015](../operations/02-bosqich.md#cr-approve-015) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → admin#2

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-016

[CR-APPROVE-016](../operations/02-bosqich.md#cr-approve-016) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → brigader#1

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-017

[CR-APPROVE-017](../operations/02-bosqich.md#cr-approve-017) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → admin#1

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-018

[CR-APPROVE-018](../operations/02-bosqich.md#cr-approve-018) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → brigader#2

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-019

[CR-APPROVE-019](../operations/02-bosqich.md#cr-approve-019) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → admin#2

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-020

[CR-APPROVE-020](../operations/02-bosqich.md#cr-approve-020) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → brigader#1

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-021

[CR-APPROVE-021](../operations/02-bosqich.md#cr-approve-021) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → admin#1

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-APPROVE-022

[CR-APPROVE-022](../operations/02-bosqich.md#cr-approve-022) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → brigader#2

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-COOP-002

[CR-COOP-002](../operations/02-bosqich.md#cr-coop-002) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q7](../open-questions/README.md#q7)

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. Bitta ref ikki uskunaga biriktirilgan, ikkala alohida chiqish mavjud.

**When** aparatchi#1 o‘z mahalliy hisobotini yopadi. Keyin aparatchi#1 o‘z apparatida Complete qiladi.

**Then** Biznes qarori ochiq (Q7). Tekshiriladigan kod natijasi — Hisobot mezoni stage va apparat. Bitta shaxsning parallel bandligi uchun alohida shart tasdiqlanmagan. Bitta local report butun stage’ni yopmaydi. Oxirgi talab bajarilgandagina umumiy yakun. Tarixda haqiqiy ishtirokchilar qoladi. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa har bir mahalliy hisobotning o‘z muallifi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-COOP-003

[CR-COOP-003](../operations/02-bosqich.md#cr-coop-003) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q39](../open-questions/README.md#q39)

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. A1 va A2 ikkala hisobotni bergan. Yuqori bosqich hamon ochiq.

**When** aparatchi#3 manbani keyin yopadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yuqori manba tugaguncha umumiy yakun kutiladi. Mavjud hisobotlar qayta ishlatiladi. Yetishmagan apparatga so‘rov qoladi. Qo‘shimcha output yo‘q. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A3 · **Avval** sessiya A1 · **Keyin** shart bajarilsa har bir mahalliy hisobotning o‘z muallifi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-COOP-004

[CR-COOP-004](../operations/02-bosqich.md#cr-coop-004) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. A1 va A2 ikkala hisobotni bergan. Yuqori bosqich hamon ochiq.

**When** aparatchi#1 manbani keyin yopadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yuqori manba tugaguncha umumiy yakun kutiladi. Mavjud hisobotlar qayta ishlatiladi. Yetishmagan apparatga so‘rov qoladi. Qo‘shimcha output yo‘q. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa har bir mahalliy hisobotning o‘z muallifi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRANSFER-001

[CR-TRANSFER-001](../operations/02-bosqich.md#cr-transfer-001) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#1 ham biriktirilgan.

**When** admin#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#1 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#1, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-002

[CR-TRANSFER-002](../operations/02-bosqich.md#cr-transfer-002) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#1 ham biriktirilgan.

**When** brigader#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#1 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#1, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A1.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-003

[CR-TRANSFER-003](../operations/02-bosqich.md#cr-transfer-003) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#2 ham biriktirilgan.

**When** admin#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#2 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#2, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-004

[CR-TRANSFER-004](../operations/02-bosqich.md#cr-transfer-004) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#2 ham biriktirilgan.

**When** brigader#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#2 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#2, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A2.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-005

[CR-TRANSFER-005](../operations/02-bosqich.md#cr-transfer-005) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. A2 faqat manbaga biriktirilgan.

**When** admin#1 ko‘chirgandan keyin A2 yangi uskunada Resume so‘raydi.

**Then** Transferning o‘zi saqlanadi, A2 ning keyingi Resume urinishigina rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** ko‘chirish saqlangan, yangi apparatda ish qayta boshlanmagan.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-006

[CR-TRANSFER-006](../operations/02-bosqich.md#cr-transfer-006) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#2

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. A2 faqat manbaga biriktirilgan.

**When** brigader#1 ko‘chirgandan keyin A2 yangi uskunada Resume so‘raydi.

**Then** Transferning o‘zi saqlanadi, A2 ning keyingi Resume urinishigina rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** ko‘chirish saqlangan, yangi apparatda ish qayta boshlanmagan.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-007

[CR-TRANSFER-007](../operations/02-bosqich.md#cr-transfer-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Manba active yoki Frozen, yangi manzilda ziddiyat bor yoki uskunalar mos emas.

**When** admin#1 transferni so‘raydi.

**Then** Transferning o‘zi rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-008

[CR-TRANSFER-008](../operations/02-bosqich.md#cr-transfer-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Manba active yoki Frozen, yangi manzilda ziddiyat bor yoki uskunalar mos emas.

**When** brigader#1 transferni so‘raydi.

**Then** Transferning o‘zi rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-009

[CR-TRANSFER-009](../operations/02-bosqich.md#cr-transfer-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Oddiy operator transfer qilishga urinadi.

**When** aparatchi#1 apparatni ko‘chirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Queue manage yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-010

[CR-TRANSFER-010](../operations/02-bosqich.md#cr-transfer-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Oddiy operator transfer qilishga urinadi.

**When** aparatchi#2 apparatni ko‘chirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Queue manage yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-011

[CR-TRANSFER-011](../operations/02-bosqich.md#cr-transfer-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Oddiy operator transfer qilishga urinadi.

**When** rezka_master#1 apparatni ko‘chirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Queue manage yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-012

[CR-TRANSFER-012](../operations/02-bosqich.md#cr-transfer-012) · P0 · NOT_COVERED · rezka_master#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Cut’dan bosma apparatiga ko‘chirish so‘ralgan.

**When** admin#1 texnologiyasi boshqa uskunaga o‘tkazmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bosma moslik tekshiruviga zid. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-013

[CR-TRANSFER-013](../operations/02-bosqich.md#cr-transfer-013) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Cut’dan bosma apparatiga ko‘chirish so‘ralgan.

**When** brigader#1 texnologiyasi boshqa uskunaga o‘tkazmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bosma moslik tekshiruviga zid. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-014

[CR-TRANSFER-014](../operations/02-bosqich.md#cr-transfer-014) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** admin#1 aparatchi#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. rezka_master#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-015

[CR-TRANSFER-015](../operations/02-bosqich.md#cr-transfer-015) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** admin#1 rezka_master#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. aparatchi#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya R1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-016

[CR-TRANSFER-016](../operations/02-bosqich.md#cr-transfer-016) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** brigader#1 aparatchi#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. rezka_master#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya A1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-TRANSFER-017

[CR-TRANSFER-017](../operations/02-bosqich.md#cr-transfer-017) · P0 · NOT_COVERED · rezka_master#1 → brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** brigader#1 rezka_master#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. aparatchi#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya R1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-005

[CR-MACHINE-005](../operations/02-bosqich.md#cr-machine-005) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** admin#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali mavjud ishsiz operatorga yangi doira beriladi.

**When** admin#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Haqiqiy roli va maqsadli tizim roli mos bo‘lishi kerak. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-006

[CR-MACHINE-006](../operations/02-bosqich.md#cr-machine-006) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali mavjud ishsiz operatorga yangi doira beriladi.

**When** brigader#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Haqiqiy roli va maqsadli tizim roli mos bo‘lishi kerak. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-007

[CR-MACHINE-007](../operations/02-bosqich.md#cr-machine-007) · P0 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 apparat doirasini belgilaydi. brigader#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 boshqa xodimga doira berishga urinadi.

**When** A1 brigader#1 biriktirishini PUT qiladi.

**Then** Maxsus yo‘l masterga, umumiy yo‘l boshqaruvchiga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-008

[CR-MACHINE-008](../operations/02-bosqich.md#cr-machine-008) · P0 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 apparat doirasini belgilaydi. admin#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 boshqa xodimga doira berishga urinadi.

**When** A1 admin#1 biriktirishini PUT qiladi.

**Then** Maxsus yo‘l masterga, umumiy yo‘l boshqaruvchiga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-009

[CR-MACHINE-009](../operations/02-bosqich.md#cr-machine-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 apparat doirasini belgilaydi. rezka_master#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 boshqa xodimga doira berishga urinadi.

**When** A1 rezka_master#1 biriktirishini PUT qiladi.

**Then** Maxsus yo‘l masterga, umumiy yo‘l boshqaruvchiga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-010

[CR-MACHINE-010](../operations/02-bosqich.md#cr-machine-010) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [F4](../inconsistencies/README.md#f4) · [Q8](../open-questions/README.md#q8)

**Given** admin#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali faol Cut ID olib tashlanadi, boshqa ID qoladi.

**When** admin#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q8). Tekshiriladigan kod natijasi — Umumiy upsert’da R ga xos active-run tekshiruvi yo‘q. Session boshqa odamga avtomatik o‘tmaydi. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-011

[CR-MACHINE-011](../operations/02-bosqich.md#cr-machine-011) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [F4](../inconsistencies/README.md#f4) · [Q8](../open-questions/README.md#q8)

**Given** brigader#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali faol Cut ID olib tashlanadi, boshqa ID qoladi.

**When** brigader#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q8). Tekshiriladigan kod natijasi — Umumiy upsert’da R ga xos active-run tekshiruvi yo‘q. Session boshqa odamga avtomatik o‘tmaydi. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-012

[CR-MACHINE-012](../operations/02-bosqich.md#cr-machine-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → aparatchi#1

**Given** rezka_master#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. rezka_master#1 A1 doirasini yangilagan, rezka_master#2 eski previous_apparatus_ids bilan qoldi.

**When** rezka_master#2 A1 ning eskirgan talqinini yuboradi.

**Then** Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-013

[CR-MACHINE-013](../operations/02-bosqich.md#cr-machine-013) · P0 · NOT_COVERED · admin#1 → rezka_master#1 → aparatchi#1

**Given** admin#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. admin#1 A1 doirasini yangilagan, rezka_master#1 eski previous_apparatus_ids bilan qoldi.

**When** rezka_master#1 A1 ning eskirgan talqinini yuboradi.

**Then** Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-MACHINE-014

[CR-MACHINE-014](../operations/02-bosqich.md#cr-machine-014) · P0 · NOT_COVERED · brigader#1 → rezka_master#1 → aparatchi#1

**Given** brigader#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. brigader#1 A1 doirasini yangilagan, rezka_master#1 eski previous_apparatus_ids bilan qoldi.

**When** rezka_master#1 A1 ning eskirgan talqinini yuboradi.

**Then** Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-003

[CR-DETAIL-003](../operations/02-bosqich.md#cr-detail-003) · P0 · CONFLICT · aparatchi#1 → aparatchi#1 · [F3](../inconsistencies/README.md#f3) · [Q9](../open-questions/README.md#q9)

**Given** aparatchi#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. O‘z ro‘yxatida Cut asset-010 bor. worker_show_all_apparatus_tabs=true. asset-007, zakaz-unrelated so‘raldi.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q9). Tekshiriladigan kod natijasi — Test 200 kutadi. Kod Cut biriktirilsa show_all ni false qiladi. 403 ikki marta kuzatildi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-004

[CR-DETAIL-004](../operations/02-bosqich.md#cr-detail-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. O‘qish davomida assignment almashtirildi.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Eski scope’dagi boshqaruv nashr qilinmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-005

[CR-DETAIL-005](../operations/02-bosqich.md#cr-detail-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. aparatchi#1 ro‘yxatida bor va order shu navbatda.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-006

[CR-DETAIL-006](../operations/02-bosqich.md#cr-detail-006) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ish navbatida. rezka_master#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. rezka_master#1 ro‘yxatida bor va order shu navbatda.

**When** rezka_master#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-007

[CR-DETAIL-007](../operations/02-bosqich.md#cr-detail-007) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ish navbatida. rezka_master#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. rezka_master#1 ro‘yxatida bor va order shu navbatda.

**When** rezka_master#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-008

[CR-DETAIL-008](../operations/02-bosqich.md#cr-detail-008) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ish navbatida. rezka_master#2 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. rezka_master#2 ro‘yxatida bor va order shu navbatda.

**When** rezka_master#2 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-009

[CR-DETAIL-009](../operations/02-bosqich.md#cr-detail-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ish navbatida. aparatchi#2 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. aparatchi#2 ro‘yxatida bor va order shu navbatda.

**When** aparatchi#2 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-DETAIL-010

[CR-DETAIL-010](../operations/02-bosqich.md#cr-detail-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ish navbatida. rezka_master#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. R bosma kartasini so‘raydi.

**When** rezka_master#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** show_all yoqilgan bo‘lsa ham R faqat Cut. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-001

[CR-EARLY-001](../operations/02-bosqich.md#cr-early-001) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-002

[CR-EARLY-002](../operations/02-bosqich.md#cr-early-002) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q39](../open-questions/README.md#q39)

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** admin#2 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-003

[CR-EARLY-003](../operations/02-bosqich.md#cr-early-003) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-004

[CR-EARLY-004](../operations/02-bosqich.md#cr-early-004) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-005

[CR-EARLY-005](../operations/02-bosqich.md#cr-early-005) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-006

[CR-EARLY-006](../operations/02-bosqich.md#cr-early-006) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** brigader#2 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-007

[CR-EARLY-007](../operations/02-bosqich.md#cr-early-007) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-008

[CR-EARLY-008](../operations/02-bosqich.md#cr-early-008) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-009

[CR-EARLY-009](../operations/02-bosqich.md#cr-early-009) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-010

[CR-EARLY-010](../operations/02-bosqich.md#cr-early-010) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EARLY-011

[CR-EARLY-011](../operations/02-bosqich.md#cr-early-011) · P1 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** aparatchi#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-012

[CR-EARLY-012](../operations/02-bosqich.md#cr-early-012) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** rezka_master#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-013

[CR-EARLY-013](../operations/02-bosqich.md#cr-early-013) · P1 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** aparatchi#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-014

[CR-EARLY-014](../operations/02-bosqich.md#cr-early-014) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** rezka_master#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-015

[CR-EARLY-015](../operations/02-bosqich.md#cr-early-015) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** admin#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-016

[CR-EARLY-016](../operations/02-bosqich.md#cr-early-016) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** brigader#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-017

[CR-EARLY-017](../operations/02-bosqich.md#cr-early-017) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** admin#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

### CR-EARLY-018

[CR-EARLY-018](../operations/02-bosqich.md#cr-early-018) · P1 · PARTIALLY_COVERED · rezka_master#1 → brigader#1

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** brigader#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.
