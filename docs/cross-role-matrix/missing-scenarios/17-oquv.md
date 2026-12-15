# Oquv bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-TRAIN-001

[CR-TRAIN-001](../operations/17-oquv.md#cr-train-001) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q54](../open-questions/README.md#q54)

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Mode yoqilgan va A ga assignment mavjud.

**When** aparatchi#1 mos o‘quv buyurtmasini ko‘radi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Virtual Laminatsiya uchun Bosma, Cut uchun oldingi Laminatsiya kirimi mumkin. training- prefiksi, amaldagi mode va canonical assignment kesishmasida virtual xarita bor. Jonli WIP, stock yoki ishlab chiqarish orderiga yozilmaydi. Virtual kirimni xodim o‘quv Start orqali ishlatishi mumkin. Manbani tahrirlashni ish boshlanganidan keyin takrorlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRAIN-002

[CR-TRAIN-002](../operations/17-oquv.md#cr-train-002) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Ayni faol Cut bo‘lsa ham R training orderni ijro qilmoqchi.

**When** rezka_master#1 training- prefiksli orderda Start qiladi.

**Then** queue_actions maxsus rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRAIN-003

[CR-TRAIN-003](../operations/17-oquv.md#cr-train-003) · P1 · NOT_COVERED · admin#1 → brigader#1

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Oddiy training workspace yozuvi.

**When** brigader#1 o‘quv xaritasini saqlaydi.

**Then** G va I kabi tor routerlar yoki buyruq vakolati to‘sadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRAIN-004

[CR-TRAIN-004](../operations/17-oquv.md#cr-train-004) · P1 · NOT_COVERED · admin#1 → tayyorlov_masteri#1

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Oddiy training workspace yozuvi.

**When** tayyorlov_masteri#1 o‘quv xaritasini saqlaydi.

**Then** G va I kabi tor routerlar yoki buyruq vakolati to‘sadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRAIN-005

[CR-TRAIN-005](../operations/17-oquv.md#cr-train-005) · P1 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Oddiy training workspace yozuvi.

**When** aparatchi#1 o‘quv xaritasini saqlaydi.

**Then** G va I kabi tor routerlar yoki buyruq vakolati to‘sadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRAIN-006

[CR-TRAIN-006](../operations/17-oquv.md#cr-train-006) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Yangi xarita, ruxsat va canonical apparat IDs.

**When** admin#1 order yaratadi va 1–100 dona virtual input so‘raydi.

**Then** Virtual manba haqiqiy apparatus IDga teng bo‘lib qolmaydi. Alohida training jadvallari. Virtual label real material sarfi emas. Virtual kirimni xodim o‘quv Start orqali ishlatishi mumkin. Manbani tahrirlashni ish boshlanganidan keyin takrorlab bo‘lmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRAIN-007

[CR-TRAIN-007](../operations/17-oquv.md#cr-train-007) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q54](../open-questions/README.md#q54)

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Yangi xarita, ruxsat va canonical apparat IDs.

**When** admin#2 order yaratadi va 1–100 dona virtual input so‘raydi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Virtual manba haqiqiy apparatus IDga teng bo‘lib qolmaydi. Alohida training jadvallari. Virtual label real material sarfi emas. Virtual kirimni xodim o‘quv Start orqali ishlatishi mumkin. Manbani tahrirlashni ish boshlanganidan keyin takrorlab bo‘lmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRAIN-008

[CR-TRAIN-008](../operations/17-oquv.md#cr-train-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Virtual navbat yoki batch allaqachon boshlangan.

**When** admin#1 yaroqli eski to‘plam o‘rniga yangi batch yaratadi.

**Then** Faol input setni yangidan yaratish blok. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRAIN-009

[CR-TRAIN-009](../operations/17-oquv.md#cr-train-009) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q54](../open-questions/README.md#q54)

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. D1 ning o‘quv rasmi id si bor.

**When** admin#2 D1 rasmiga bevosita kiradi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Lookup yoki delete owner_key(admin,current_ref) bilan. Rasm boshqa ownerga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-001

[CR-TRRUN-001](../operations/17-oquv.md#cr-trrun-001) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Virtual Cut uchun kadrlar va o‘lchovlar to‘liq.

**When** aparatchi#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Kunlik tarixda haqiqiy mahsulot bilan aralashmaslik. Joriy training control bo‘yicha tanlash. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRRUN-002

[CR-TRRUN-002](../operations/17-oquv.md#cr-trrun-002) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Kadr soni yetishmaydi.

**When** aparatchi#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Output oldidan rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-003

[CR-TRRUN-003](../operations/17-oquv.md#cr-trrun-003) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q37](../open-questions/README.md#q37)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Bir xil training apparatus mode va ikkala profilga assignment berilgan.

**When** aparatchi#2 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Biznes qarori ochiq (Q37). Tekshiriladigan kod natijasi — Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRRUN-004

[CR-TRRUN-004](../operations/17-oquv.md#cr-trrun-004) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q37](../open-questions/README.md#q37)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Bir xil training apparatus mode va ikkala profilga assignment berilgan.

**When** aparatchi#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Biznes qarori ochiq (Q37). Tekshiriladigan kod natijasi — Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRRUN-005

[CR-TRRUN-005](../operations/17-oquv.md#cr-trrun-005) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q37](../open-questions/README.md#q37)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Bir xil training apparatus mode va ikkala profilga assignment berilgan.

**When** aparatchi#3 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Biznes qarori ochiq (Q37). Tekshiriladigan kod natijasi — Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A3 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRRUN-006

[CR-TRRUN-006](../operations/17-oquv.md#cr-trrun-006) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Operator sifatida training queue-action so‘ralgan.

**When** rezka_master#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** A overlay yo‘q yoki R maxsus to‘sig‘i bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-007

[CR-TRRUN-007](../operations/17-oquv.md#cr-trrun-007) · P1 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Operator sifatida training queue-action so‘ralgan.

**When** admin#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** A overlay yo‘q yoki R maxsus to‘sig‘i bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-008

[CR-TRRUN-008](../operations/17-oquv.md#cr-trrun-008) · P1 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Operator sifatida training queue-action so‘ralgan.

**When** brigader#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** A overlay yo‘q yoki R maxsus to‘sig‘i bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-009

[CR-TRRUN-009](../operations/17-oquv.md#cr-trrun-009) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1

**Given** D1 virtual apparat va o‘quv orderini tayyorlagan. Virtual xomashyo biriktirilgan. A1 hech bir barcode skan qilmagan.

**When** aparatchi#1 virtual Start yuboradi.

**Then** scan_satisfied=false. Virtual Start rad. O‘quv navbati avvalgi holatida. Real material, stock va operator tarixi o‘zgarmaydi. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-010

[CR-TRRUN-010](../operations/17-oquv.md#cr-trrun-010) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#2

**Given** D1 virtual apparat va o‘quv orderini tayyorlagan. Virtual xomashyo biriktirilgan. A2 biriktirilgan to‘plamdan tashqari boshqa rulon QRini ham yuboradi.

**When** aparatchi#2 virtual Start yuboradi.

**Then** scan_satisfied=false. Virtual Start rad. O‘quv navbati avvalgi holatida. Real material, stock va operator tarixi o‘zgarmaydi. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

### CR-TRRUN-011

[CR-TRRUN-011](../operations/17-oquv.md#cr-trrun-011) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q54](../open-questions/README.md#q54)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. D1 apparat yoki umumiy o‘quv navbatini tozaladi.

**When** admin#1 restart qiladi, aparatchi#1 qayta o‘qiydi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Faqat mini_training queue va eventlar. Yangi ko‘rinishdan oldin eski controls bilan ishlash xavfli. Tanlangan trening scope qayta boshlanadi. Haqiqiy navbat va stock o‘z holida qoladi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TRRUN-012

[CR-TRRUN-012](../operations/17-oquv.md#cr-trrun-012) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 → aparatchi#1 · [Q54](../open-questions/README.md#q54)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. D1 apparat yoki umumiy o‘quv navbatini tozaladi.

**When** admin#1 restart qiladi, aparatchi#1 qayta o‘qiydi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Faqat mini_training queue va eventlar. Yangi ko‘rinishdan oldin eski controls bilan ishlash xavfli. Tanlangan trening scope qayta boshlanadi. Haqiqiy navbat va stock o‘z holida qoladi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
