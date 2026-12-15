# Uch va undan ortiq qadamli holatlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Bu bo‘limdagi A, B, C shakl ustunida shaxsni anglatadi. Yo‘l ustunida rol kodi va mahalliy raqam ishlatiladi. Masalan A1 → R1 → A2 uch xil shaxs, ikki xil rol. A1 → R1 → A1 esa avvalgi operatorning qaytishi. Bir xil profilning yangi so‘rovi ham qadam sifatida ko‘rsatilishi mumkin. Ayrim yo‘llar obyekt tarixi va qabul qiluvchi profilni ko‘rsatadi. Aynan qaysi yozuv ustida kim ishlashi IDdagi When qismida berilgan.

| Shakl | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| A → B → A | 175 | 10 | 45 | 120 | 0 | 0 | 3 |
| A → B → C | 184 | 11 | 35 | 138 | 0 | 0 | 5 |
| A → A → B | 8 | 0 | 0 | 8 | 0 | 0 | 0 |
| A → A → A | 4 | 0 | 0 | 4 | 0 | 0 | 0 |
| A → B → B | 12 | 1 | 0 | 11 | 0 | 0 | 0 |
| 4+ qadam | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| A → B → A → B | 2 | 2 | 0 | 0 | 0 | 0 | 2 |
| Barchasi | 386 | 24 | 80 | 282 | 0 | 0 | 10 |

## Qayta tekshirish

1. Har qadamdan oldin aynan o‘sha vaqtdagi sessiya, assignment, operator, revision yoki tokenni oling. Boshqa foydalanuvchi uchun eski ekranni saqlab qo‘ying.
2. Oraliq qadamni tugatib, yangi doirani mustaqil sessiyada qayta o‘qing. Claim, sessiya va ishlab chiqaruvchi uchta alohida identifikator bo‘lishi mumkin.
3. Oxirgi qadamdan keyin dastlabki va hozirgi operator hamda keyingi oluvchi ko‘rinishini tekshiring. Rad holatida faqat oxirgi so‘rovdan oldingi nusxa bilan solishtiring.
4. Retry yoki poyga bo‘lsa idempotency kaliti, receipt, miqdor, audit va zaxira bittaligini tekshiring. Bildirishnomaning borligi commit isboti emas.

## Sessiya

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → A2 → A1 | A1 | [CR-SHIFT-008](../operations/01-sessiya.md#cr-shift-008) | DENIED | NOT_COVERED | Explicit handoff uchun oddiy Resume checkpointi yaratilmaydi. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-SHIFT-009](../operations/01-sessiya.md#cr-shift-009) | DENIED | NOT_COVERED | Explicit handoff uchun oddiy Resume checkpointi yaratilmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-REPAUSE-009](../operations/01-sessiya.md#cr-repause-009) | DENIED | NOT_COVERED | aparatchi#1 endi Resume egasi emas. Sessiya aparatchi#2 da active qoladi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-REPAUSE-010](../operations/01-sessiya.md#cr-repause-010) | DENIED | NOT_COVERED | aparatchi#1 endi Resume egasi emas. Sessiya rezka_master#1 da active qoladi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-REPAUSE-011](../operations/01-sessiya.md#cr-repause-011) | DENIED | NOT_COVERED | rezka_master#1 endi Resume egasi emas. Sessiya aparatchi#1 da active qoladi. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-REPAUSE-012](../operations/01-sessiya.md#cr-repause-012) | DENIED | NOT_COVERED | rezka_master#1 endi Resume egasi emas. Sessiya rezka_master#2 da active qoladi. |
| A → A → B | A1 → A1 → A2 | A2 | [CR-REPAUSE-013](../operations/01-sessiya.md#cr-repause-013) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → A → B | A1 → A1 → R1 | R1 | [CR-REPAUSE-014](../operations/01-sessiya.md#cr-repause-014) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-REPAUSE-015](../operations/01-sessiya.md#cr-repause-015) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | A1 → A2 → R1 | R1 | [CR-REPAUSE-016](../operations/01-sessiya.md#cr-repause-016) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-REPAUSE-017](../operations/01-sessiya.md#cr-repause-017) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | A1 → R1 → R2 | R2 | [CR-REPAUSE-018](../operations/01-sessiya.md#cr-repause-018) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | R1 → A1 → A2 | A2 | [CR-REPAUSE-019](../operations/01-sessiya.md#cr-repause-019) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | R1 → A1 → R2 | R2 | [CR-REPAUSE-020](../operations/01-sessiya.md#cr-repause-020) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → A → B | R1 → R1 → A1 | A1 | [CR-REPAUSE-021](../operations/01-sessiya.md#cr-repause-021) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → A → B | R1 → R1 → R2 | R2 | [CR-REPAUSE-022](../operations/01-sessiya.md#cr-repause-022) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | R1 → R2 → A1 | A1 | [CR-REPAUSE-023](../operations/01-sessiya.md#cr-repause-023) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | R1 → R2 → R3 | R3 | [CR-REPAUSE-024](../operations/01-sessiya.md#cr-repause-024) | DENIED | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-REPAUSE-025](../operations/01-sessiya.md#cr-repause-025) | DENIED | COVERED | Rol ham solishtiriladi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-REPAUSE-026](../operations/01-sessiya.md#cr-repause-026) | DENIED | COVERED | A1 rad etilgach A2 o‘zi bajaradi. |
| A → A → A | A1 → A1 → A1 | A1 | [CR-REPAUSE-045](../operations/01-sessiya.md#cr-repause-045) | ALLOWED | NOT_COVERED | Kvitansiya asl actor, order va apparatga mos. |
| A → B → B | A1 → A2 → A2 | A2 | [CR-REPAUSE-046](../operations/01-sessiya.md#cr-repause-046) | ALLOWED | NOT_COVERED | Kvitansiya asl actor, order va apparatga mos. |
| A → B → B | A1 → R1 → R1 | R1 | [CR-REPAUSE-047](../operations/01-sessiya.md#cr-repause-047) | ALLOWED | NOT_COVERED | Kvitansiya asl actor, order va apparatga mos. |
| A → B → B | R1 → A1 → A1 | A1 | [CR-REPAUSE-048](../operations/01-sessiya.md#cr-repause-048) | ALLOWED | NOT_COVERED | Kvitansiya asl actor, order va apparatga mos. |
| A → A → A | R1 → R1 → R1 | R1 | [CR-REPAUSE-049](../operations/01-sessiya.md#cr-repause-049) | ALLOWED | NOT_COVERED | Kvitansiya asl actor, order va apparatga mos. |
| A → B → B | R1 → R2 → R2 | R2 | [CR-REPAUSE-050](../operations/01-sessiya.md#cr-repause-050) | ALLOWED | NOT_COVERED | Kvitansiya asl actor, order va apparatga mos. |
| A → A → B | A1 → A1 → G1 | G1 | [CR-REPAUSE-052](../operations/01-sessiya.md#cr-repause-052) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → A → B | A1 → A1 → D1 | D1 | [CR-REPAUSE-053](../operations/01-sessiya.md#cr-repause-053) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | A1 → A2 → G1 | G1 | [CR-REPAUSE-054](../operations/01-sessiya.md#cr-repause-054) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | A1 → A2 → D1 | D1 | [CR-REPAUSE-055](../operations/01-sessiya.md#cr-repause-055) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | A1 → R1 → G1 | G1 | [CR-REPAUSE-056](../operations/01-sessiya.md#cr-repause-056) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | A1 → R1 → D1 | D1 | [CR-REPAUSE-057](../operations/01-sessiya.md#cr-repause-057) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | R1 → A1 → G1 | G1 | [CR-REPAUSE-058](../operations/01-sessiya.md#cr-repause-058) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | R1 → A1 → D1 | D1 | [CR-REPAUSE-059](../operations/01-sessiya.md#cr-repause-059) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → A → B | R1 → R1 → G1 | G1 | [CR-REPAUSE-060](../operations/01-sessiya.md#cr-repause-060) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → A → B | R1 → R1 → D1 | D1 | [CR-REPAUSE-061](../operations/01-sessiya.md#cr-repause-061) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | R1 → R2 → G1 | G1 | [CR-REPAUSE-062](../operations/01-sessiya.md#cr-repause-062) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → C | R1 → R2 → D1 | D1 | [CR-REPAUSE-063](../operations/01-sessiya.md#cr-repause-063) | DENIED | NOT_COVERED | Handler is_apparatus_operator talab qiladi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-TEMP-016](../operations/01-sessiya.md#cr-temp-016) | DENIED | NOT_COVERED | Kvitansiyadagi actor stopni bajargan aparatchi#2. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-TEMP-017](../operations/01-sessiya.md#cr-temp-017) | DENIED | NOT_COVERED | Kvitansiyadagi actor stopni bajargan rezka_master#1. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-TEMP-018](../operations/01-sessiya.md#cr-temp-018) | DENIED | NOT_COVERED | Kvitansiyadagi actor stopni bajargan aparatchi#1. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-TEMP-019](../operations/01-sessiya.md#cr-temp-019) | DENIED | NOT_COVERED | Kvitansiyadagi actor stopni bajargan rezka_master#2. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-TEMPRESUME-007](../operations/01-sessiya.md#cr-tempresume-007) | ALLOWED | NOT_COVERED | Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-TEMPRESUME-008](../operations/01-sessiya.md#cr-tempresume-008) | ALLOWED | NOT_COVERED | Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-TEMPRESUME-009](../operations/01-sessiya.md#cr-tempresume-009) | ALLOWED | NOT_COVERED | Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-TEMPRESUME-010](../operations/01-sessiya.md#cr-tempresume-010) | ALLOWED | NOT_COVERED | Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-TEMPRESUME-011](../operations/01-sessiya.md#cr-tempresume-011) | ALLOWED | NOT_COVERED | Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | A1 → A2 → R1 | R1 | [CR-TEMPRESUME-012](../operations/01-sessiya.md#cr-tempresume-012) | ALLOWED | NOT_COVERED | Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-TEMPRESUME-013](../operations/01-sessiya.md#cr-tempresume-013) | ALLOWED | NOT_COVERED | Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | A1 → R1 → R2 | R2 | [CR-TEMPRESUME-014](../operations/01-sessiya.md#cr-tempresume-014) | ALLOWED | NOT_COVERED | Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | R1 → A1 → A2 | A2 | [CR-TEMPRESUME-015](../operations/01-sessiya.md#cr-tempresume-015) | ALLOWED | NOT_COVERED | Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | R1 → A1 → R2 | R2 | [CR-TEMPRESUME-016](../operations/01-sessiya.md#cr-tempresume-016) | ALLOWED | NOT_COVERED | Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | R1 → R2 → A1 | A1 | [CR-TEMPRESUME-017](../operations/01-sessiya.md#cr-tempresume-017) | ALLOWED | NOT_COVERED | Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → B → C | R1 → R2 → R3 | R3 | [CR-TEMPRESUME-018](../operations/01-sessiya.md#cr-tempresume-018) | ALLOWED | NOT_COVERED | Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. |
| A → A → A | A1 → A1 → A1 | A1 | [CR-TEMPRESUME-031](../operations/01-sessiya.md#cr-tempresume-031) | DENIED | NOT_COVERED | Bunday Resume oddiy Re-pause tokenini chiqarmaydi. |
| A → B → B | A1 → A2 → A2 | A2 | [CR-TEMPRESUME-032](../operations/01-sessiya.md#cr-tempresume-032) | DENIED | NOT_COVERED | Bunday Resume oddiy Re-pause tokenini chiqarmaydi. |
| A → B → B | A1 → R1 → R1 | R1 | [CR-TEMPRESUME-033](../operations/01-sessiya.md#cr-tempresume-033) | DENIED | NOT_COVERED | Bunday Resume oddiy Re-pause tokenini chiqarmaydi. |
| A → B → B | R1 → A1 → A1 | A1 | [CR-TEMPRESUME-034](../operations/01-sessiya.md#cr-tempresume-034) | DENIED | NOT_COVERED | Bunday Resume oddiy Re-pause tokenini chiqarmaydi. |
| A → A → A | R1 → R1 → R1 | R1 | [CR-TEMPRESUME-035](../operations/01-sessiya.md#cr-tempresume-035) | DENIED | NOT_COVERED | Bunday Resume oddiy Re-pause tokenini chiqarmaydi. |
| A → B → B | R1 → R2 → R2 | R2 | [CR-TEMPRESUME-036](../operations/01-sessiya.md#cr-tempresume-036) | DENIED | NOT_COVERED | Bunday Resume oddiy Re-pause tokenini chiqarmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-CANCEL-010](../operations/01-sessiya.md#cr-cancel-010) | DENIED | NOT_COVERED | Boshlovchi qaytgan bo‘lsa ham eski checkpoint endi mos emas. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-CANCEL-011](../operations/01-sessiya.md#cr-cancel-011) | DENIED | NOT_COVERED | Boshlovchi qaytgan bo‘lsa ham eski checkpoint endi mos emas. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-RETURN-010](../operations/01-sessiya.md#cr-return-010) | DENIED | NOT_COVERED | Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-RETURN-011](../operations/01-sessiya.md#cr-return-011) | DENIED | NOT_COVERED | Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. |
| A → B → B | A1 → A2 → A2 | A2 | [CR-RETURN-012](../operations/01-sessiya.md#cr-return-012) | DENIED | NOT_COVERED | Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. |
| A → B → B | A1 → R1 → R1 | R1 | [CR-RETURN-013](../operations/01-sessiya.md#cr-return-013) | DENIED | NOT_COVERED | Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-RETURN-014](../operations/01-sessiya.md#cr-return-014) | DENIED | NOT_COVERED | Begona xodimga ishlatilmagan rulon ham berilmaydi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-RETURN-015](../operations/01-sessiya.md#cr-return-015) | DENIED | NOT_COVERED | Begona xodimga ishlatilmagan rulon ham berilmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-REOPEN-013](../operations/01-sessiya.md#cr-reopen-013) | ALLOWED | NOT_COVERED | Mavjud downstream ish tortib olinmaydi. Faqat source input bo‘yicha davom. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-RECLOSE-009](../operations/01-sessiya.md#cr-reclose-009) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-RECLOSE-010](../operations/01-sessiya.md#cr-reclose-010) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-RECLOSE-011](../operations/01-sessiya.md#cr-reclose-011) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-RECLOSE-012](../operations/01-sessiya.md#cr-reclose-012) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-RECLOSE-013](../operations/01-sessiya.md#cr-reclose-013) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | A1 → A2 → R1 | R1 | [CR-RECLOSE-014](../operations/01-sessiya.md#cr-reclose-014) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-RECLOSE-015](../operations/01-sessiya.md#cr-reclose-015) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | A1 → R1 → R2 | R2 | [CR-RECLOSE-016](../operations/01-sessiya.md#cr-reclose-016) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | R1 → A1 → A2 | A2 | [CR-RECLOSE-017](../operations/01-sessiya.md#cr-reclose-017) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | R1 → A1 → R2 | R2 | [CR-RECLOSE-018](../operations/01-sessiya.md#cr-reclose-018) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | R1 → R2 → A1 | A1 | [CR-RECLOSE-019](../operations/01-sessiya.md#cr-reclose-019) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → C | R1 → R2 → R3 | R3 | [CR-RECLOSE-020](../operations/01-sessiya.md#cr-reclose-020) | DENIED | NOT_COVERED | Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. |
| A → B → B | A1 → R1 → R1 | R1 | [CR-RECLOSE-022](../operations/01-sessiya.md#cr-reclose-022) | ALLOWED | COVERED | Yangi sessiya egasi R1. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-PREFLIGHT-015](../operations/01-sessiya.md#cr-preflight-015) | DENIED | NOT_COVERED | Revision bir sikl eskirgan, yangi qaror yozilmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-FINISH-008](../operations/01-sessiya.md#cr-finish-008) | ALLOWED | NOT_COVERED | Hozirgi operator aparatchi#2, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-FINISH-009](../operations/01-sessiya.md#cr-finish-009) | ALLOWED | NOT_COVERED | Hozirgi operator rezka_master#1, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-FINISH-010](../operations/01-sessiya.md#cr-finish-010) | ALLOWED | NOT_COVERED | Hozirgi operator aparatchi#1, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-FINISH-011](../operations/01-sessiya.md#cr-finish-011) | ALLOWED | NOT_COVERED | Hozirgi operator rezka_master#2, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-FINISH-012](../operations/01-sessiya.md#cr-finish-012) | ALLOWED | NOT_COVERED | Hozirgi operator aparatchi#2, yakunlashni aparatchi#3 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | A1 → A2 → R1 | R1 | [CR-FINISH-013](../operations/01-sessiya.md#cr-finish-013) | ALLOWED | NOT_COVERED | Hozirgi operator aparatchi#2, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-FINISH-014](../operations/01-sessiya.md#cr-finish-014) | ALLOWED | NOT_COVERED | Hozirgi operator rezka_master#1, yakunlashni aparatchi#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | A1 → R1 → R2 | R2 | [CR-FINISH-015](../operations/01-sessiya.md#cr-finish-015) | ALLOWED | NOT_COVERED | Hozirgi operator rezka_master#1, yakunlashni rezka_master#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | R1 → A1 → A2 | A2 | [CR-FINISH-016](../operations/01-sessiya.md#cr-finish-016) | ALLOWED | NOT_COVERED | Hozirgi operator aparatchi#1, yakunlashni aparatchi#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | R1 → A1 → R2 | R2 | [CR-FINISH-017](../operations/01-sessiya.md#cr-finish-017) | ALLOWED | NOT_COVERED | Hozirgi operator aparatchi#1, yakunlashni rezka_master#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | R1 → R2 → A1 | A1 | [CR-FINISH-018](../operations/01-sessiya.md#cr-finish-018) | ALLOWED | NOT_COVERED | Hozirgi operator rezka_master#2, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |
| A → B → C | R1 → R2 → R3 | R3 | [CR-FINISH-019](../operations/01-sessiya.md#cr-finish-019) | ALLOWED | NOT_COVERED | Hozirgi operator rezka_master#2, yakunlashni rezka_master#3 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. |

## Bosqich

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → D1 → A1 | A1 | [CR-FREEZE-001](../operations/02-bosqich.md#cr-freeze-001) | ALLOWED | PARTIALLY_COVERED | Scope va boshqa sog‘lom bosqichlar mustaqil. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-FREEZE-002](../operations/02-bosqich.md#cr-freeze-002) | ALLOWED | COVERED | A1 ning ref qiymati audit uchun saqlanadi. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-FREEZE-003](../operations/02-bosqich.md#cr-freeze-003) | ALLOWED | NOT_COVERED | Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-FREEZE-004](../operations/02-bosqich.md#cr-freeze-004) | ALLOWED | NOT_COVERED | Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. |
| A → B → A | R1 → G1 → R1 | R1 | [CR-FREEZE-005](../operations/02-bosqich.md#cr-freeze-005) | ALLOWED | NOT_COVERED | Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. |
| A → B → C | R1 → G1 → R2 | R2 | [CR-FREEZE-006](../operations/02-bosqich.md#cr-freeze-006) | ALLOWED | NOT_COVERED | Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. |
| A → B → A | R1 → D1 → R1 | R1 | [CR-FREEZE-007](../operations/02-bosqich.md#cr-freeze-007) | ALLOWED | NOT_COVERED | Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. |
| A → B → C | R1 → D1 → R2 | R2 | [CR-FREEZE-008](../operations/02-bosqich.md#cr-freeze-008) | ALLOWED | NOT_COVERED | Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. |
| A → B → C | A1 → G1 → R1 | R1 | [CR-FREEZE-009](../operations/02-bosqich.md#cr-freeze-009) | DENIED | NOT_COVERED | Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. |
| A → B → C | A1 → D1 → R1 | R1 | [CR-FREEZE-010](../operations/02-bosqich.md#cr-freeze-010) | DENIED | NOT_COVERED | Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. |
| A → B → C | R1 → D1 → A1 | A1 | [CR-FREEZE-011](../operations/02-bosqich.md#cr-freeze-011) | DENIED | NOT_COVERED | Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. |
| A → B → C | R1 → G1 → A1 | A1 | [CR-FREEZE-012](../operations/02-bosqich.md#cr-freeze-012) | DENIED | NOT_COVERED | Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-FREEZE-013](../operations/02-bosqich.md#cr-freeze-013) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-FREEZE-014](../operations/02-bosqich.md#cr-freeze-014) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | A1 → D1 → R1 | R1 | [CR-FREEZE-015](../operations/02-bosqich.md#cr-freeze-015) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-FREEZE-016](../operations/02-bosqich.md#cr-freeze-016) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-FREEZE-017](../operations/02-bosqich.md#cr-freeze-017) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | A1 → G1 → R1 | R1 | [CR-FREEZE-018](../operations/02-bosqich.md#cr-freeze-018) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | R1 → D1 → A1 | A1 | [CR-FREEZE-019](../operations/02-bosqich.md#cr-freeze-019) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → A | R1 → D1 → R1 | R1 | [CR-FREEZE-020](../operations/02-bosqich.md#cr-freeze-020) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | R1 → D1 → R2 | R2 | [CR-FREEZE-021](../operations/02-bosqich.md#cr-freeze-021) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | R1 → G1 → A1 | A1 | [CR-FREEZE-022](../operations/02-bosqich.md#cr-freeze-022) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → A | R1 → G1 → R1 | R1 | [CR-FREEZE-023](../operations/02-bosqich.md#cr-freeze-023) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → C | R1 → G1 → R2 | R2 | [CR-FREEZE-024](../operations/02-bosqich.md#cr-freeze-024) | DENIED | NOT_COVERED | Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. |
| A → B → A | A1 → D1 → A1 | D1 | [CR-FREEZE-025](../operations/02-bosqich.md#cr-freeze-025) | DENIED | NOT_COVERED | Boshqa stage muzlatilmaydi. |
| 4+ qadam | A1 → D1 → A1 → A1 | A1 | [CR-FREEZE-028](../operations/02-bosqich.md#cr-freeze-028) | ALLOWED | NOT_COVERED | Bir stage javobi yetarli emas. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-UNFREEZE-011](../operations/02-bosqich.md#cr-unfreeze-011) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-UNFREEZE-012](../operations/02-bosqich.md#cr-unfreeze-012) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | A1 → D1 → R1 | R1 | [CR-UNFREEZE-013](../operations/02-bosqich.md#cr-unfreeze-013) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-UNFREEZE-014](../operations/02-bosqich.md#cr-unfreeze-014) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-UNFREEZE-015](../operations/02-bosqich.md#cr-unfreeze-015) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | A1 → G1 → R1 | R1 | [CR-UNFREEZE-016](../operations/02-bosqich.md#cr-unfreeze-016) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | R1 → D1 → A1 | A1 | [CR-UNFREEZE-017](../operations/02-bosqich.md#cr-unfreeze-017) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → A | R1 → D1 → R1 | R1 | [CR-UNFREEZE-018](../operations/02-bosqich.md#cr-unfreeze-018) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | R1 → D1 → R2 | R2 | [CR-UNFREEZE-019](../operations/02-bosqich.md#cr-unfreeze-019) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | R1 → G1 → A1 | A1 | [CR-UNFREEZE-020](../operations/02-bosqich.md#cr-unfreeze-020) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → A | R1 → G1 → R1 | R1 | [CR-UNFREEZE-021](../operations/02-bosqich.md#cr-unfreeze-021) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | R1 → G1 → R2 | R2 | [CR-UNFREEZE-022](../operations/02-bosqich.md#cr-unfreeze-022) | ALLOWED | NOT_COVERED | Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. |
| A → B → C | A1 → D1 → D2 | D2 | [CR-APPROVE-015](../operations/02-bosqich.md#cr-approve-015) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | A1 → D1 → G1 | G1 | [CR-APPROVE-016](../operations/02-bosqich.md#cr-approve-016) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | A1 → G1 → D1 | D1 | [CR-APPROVE-017](../operations/02-bosqich.md#cr-approve-017) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | A1 → G1 → G2 | G2 | [CR-APPROVE-018](../operations/02-bosqich.md#cr-approve-018) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | R1 → D1 → D2 | D2 | [CR-APPROVE-019](../operations/02-bosqich.md#cr-approve-019) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | R1 → D1 → G1 | G1 | [CR-APPROVE-020](../operations/02-bosqich.md#cr-approve-020) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | R1 → G1 → D1 | D1 | [CR-APPROVE-021](../operations/02-bosqich.md#cr-approve-021) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | R1 → G1 → G2 | G2 | [CR-APPROVE-022](../operations/02-bosqich.md#cr-approve-022) | DENIED | NOT_COVERED | Pending va in_progress shartlari endi mavjud emas. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-COOP-003](../operations/02-bosqich.md#cr-coop-003) | CONDITIONAL | NOT_COVERED | Yuqori manba tugaguncha umumiy yakun kutiladi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-COOP-004](../operations/02-bosqich.md#cr-coop-004) | CONDITIONAL | NOT_COVERED | Yuqori manba tugaguncha umumiy yakun kutiladi. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-TRANSFER-001](../operations/02-bosqich.md#cr-transfer-001) | ALLOWED | NOT_COVERED | Transfer va Resume ikki alohida commit. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-TRANSFER-002](../operations/02-bosqich.md#cr-transfer-002) | ALLOWED | NOT_COVERED | Transfer va Resume ikki alohida commit. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-TRANSFER-003](../operations/02-bosqich.md#cr-transfer-003) | ALLOWED | NOT_COVERED | Transfer va Resume ikki alohida commit. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-TRANSFER-004](../operations/02-bosqich.md#cr-transfer-004) | ALLOWED | NOT_COVERED | Transfer va Resume ikki alohida commit. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-TRANSFER-005](../operations/02-bosqich.md#cr-transfer-005) | DENIED | NOT_COVERED | Transferning o‘zi saqlanadi, A2 ning keyingi Resume urinishigina rad. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-TRANSFER-006](../operations/02-bosqich.md#cr-transfer-006) | DENIED | NOT_COVERED | Transferning o‘zi saqlanadi, A2 ning keyingi Resume urinishigina rad. |
| A → B → C | A1 → D1 → R1 | D1 | [CR-TRANSFER-014](../operations/02-bosqich.md#cr-transfer-014) | DENIED | NOT_COVERED | Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. |
| A → B → C | R1 → D1 → A1 | D1 | [CR-TRANSFER-015](../operations/02-bosqich.md#cr-transfer-015) | DENIED | NOT_COVERED | Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. |
| A → B → C | A1 → G1 → R1 | G1 | [CR-TRANSFER-016](../operations/02-bosqich.md#cr-transfer-016) | DENIED | NOT_COVERED | Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. |
| A → B → C | R1 → G1 → A1 | G1 | [CR-TRANSFER-017](../operations/02-bosqich.md#cr-transfer-017) | DENIED | NOT_COVERED | Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. |
| A → B → C | R1 → R2 → A1 | R2 | [CR-MACHINE-012](../operations/02-bosqich.md#cr-machine-012) | DENIED | NOT_COVERED | Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. |
| A → B → C | D1 → R1 → A1 | R1 | [CR-MACHINE-013](../operations/02-bosqich.md#cr-machine-013) | DENIED | NOT_COVERED | Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. |
| A → B → C | G1 → R1 → A1 | R1 | [CR-MACHINE-014](../operations/02-bosqich.md#cr-machine-014) | DENIED | NOT_COVERED | Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. |

## Reja

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | S1 → D1 → A1 | A1 | [CR-ORDER-017](../operations/03-reja.md#cr-order-017) | CONDITIONAL | NOT_COVERED | Order ochish va Start ikki mustaqil amal. |
| A → B → C | S1 → G1 → R1 | R1 | [CR-ORDER-018](../operations/03-reja.md#cr-order-018) | CONDITIONAL | NOT_COVERED | Order ochish va Start ikki mustaqil amal. |
| A → B → C | D1 → G1 → A1 | A1 | [CR-ORDER-019](../operations/03-reja.md#cr-order-019) | CONDITIONAL | NOT_COVERED | Order ochish va Start ikki mustaqil amal. |
| A → B → C | G1 → D1 → R1 | R1 | [CR-ORDER-020](../operations/03-reja.md#cr-order-020) | CONDITIONAL | NOT_COVERED | Order ochish va Start ikki mustaqil amal. |
| A → B → A | D1 → G1 → D1 | D1 | [CR-MAP-021](../operations/03-reja.md#cr-map-021) | DENIED | NOT_COVERED | Stale tahrir keyingi holatni bosmasin. |
| A → B → A | G1 → D1 → G1 | G1 | [CR-MAP-022](../operations/03-reja.md#cr-map-022) | DENIED | NOT_COVERED | Stale tahrir keyingi holatni bosmasin. |
| A → B → C | S1 → D1 → G1 | G1 | [CR-MAP-023](../operations/03-reja.md#cr-map-023) | DENIED | NOT_COVERED | Stale tahrir keyingi holatni bosmasin. |
| A → B → A | D1 → A1 → D1 | D1 | [CR-QUEUE-022](../operations/03-reja.md#cr-queue-022) | DENIED | PARTIALLY_COVERED | Aktiv bo‘lib qolgan qatordagi eski move rad. |
| A → B → A | G1 → A1 → G1 | G1 | [CR-QUEUE-023](../operations/03-reja.md#cr-queue-023) | DENIED | PARTIALLY_COVERED | Aktiv bo‘lib qolgan qatordagi eski move rad. |
| A → B → C | D1 → R1 → G1 | G1 | [CR-QUEUE-024](../operations/03-reja.md#cr-queue-024) | DENIED | PARTIALLY_COVERED | Aktiv bo‘lib qolgan qatordagi eski move rad. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-CAPACITY-012](../operations/03-reja.md#cr-capacity-012) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-CAPACITY-013](../operations/03-reja.md#cr-capacity-013) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | A1 → D1 → R1 | R1 | [CR-CAPACITY-014](../operations/03-reja.md#cr-capacity-014) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-CAPACITY-015](../operations/03-reja.md#cr-capacity-015) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-CAPACITY-016](../operations/03-reja.md#cr-capacity-016) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | A1 → G1 → R1 | R1 | [CR-CAPACITY-017](../operations/03-reja.md#cr-capacity-017) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | R1 → D1 → A1 | A1 | [CR-CAPACITY-018](../operations/03-reja.md#cr-capacity-018) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → A | R1 → D1 → R1 | R1 | [CR-CAPACITY-019](../operations/03-reja.md#cr-capacity-019) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | R1 → D1 → R2 | R2 | [CR-CAPACITY-020](../operations/03-reja.md#cr-capacity-020) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | R1 → G1 → A1 | A1 | [CR-CAPACITY-021](../operations/03-reja.md#cr-capacity-021) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → A | R1 → G1 → R1 | R1 | [CR-CAPACITY-022](../operations/03-reja.md#cr-capacity-022) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → C | R1 → G1 → R2 | R2 | [CR-CAPACITY-023](../operations/03-reja.md#cr-capacity-023) | CONDITIONAL | NOT_COVERED | Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-REZSET-010](../operations/03-reja.md#cr-rezset-010) | ALLOWED | NOT_COVERED | Tovar yo‘li o‘zgarmagan bo‘lsa bekor qilishga to‘sqinlik qilmasligi kerak. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-REZFRAME-013](../operations/03-reja.md#cr-rezframe-013) | DENIED | NOT_COVERED | Eski cycle yangi rulonni qayta ishlamasligi kerak. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-REZFRAME-014](../operations/03-reja.md#cr-rezframe-014) | DENIED | NOT_COVERED | Eski cycle yangi rulonni qayta ishlamasligi kerak. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-REZFRAME-015](../operations/03-reja.md#cr-rezframe-015) | DENIED | NOT_COVERED | Eski cycle yangi rulonni qayta ishlamasligi kerak. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-REZFRAME-016](../operations/03-reja.md#cr-rezframe-016) | DENIED | NOT_COVERED | Eski cycle yangi rulonni qayta ishlamasligi kerak. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-ASTATKA-012](../operations/03-reja.md#cr-astatka-012) | DENIED | NOT_COVERED | Ayni apparat bo‘lsa ham eski anketa mos emas. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-ASTATKA-013](../operations/03-reja.md#cr-astatka-013) | DENIED | NOT_COVERED | Ayni apparat bo‘lsa ham eski anketa mos emas. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-ASTATKA-014](../operations/03-reja.md#cr-astatka-014) | DENIED | NOT_COVERED | Ayni apparat bo‘lsa ham eski anketa mos emas. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-ASTATKA-015](../operations/03-reja.md#cr-astatka-015) | DENIED | NOT_COVERED | Ayni apparat bo‘lsa ham eski anketa mos emas. |

## Wip

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → R1 → A1 | A1 | [CR-WIP-019](../operations/04-wip.md#cr-wip-019) | CONDITIONAL | NOT_COVERED | Har keyingi actor oldingi output QRini ishlatadi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-WIP-020](../operations/04-wip.md#cr-wip-020) | CONDITIONAL | NOT_COVERED | Har keyingi actor oldingi output QRini ishlatadi. |
| A → B → C | A1 → A2 → R1 | R1 | [CR-WIP-021](../operations/04-wip.md#cr-wip-021) | CONDITIONAL | NOT_COVERED | Har keyingi actor oldingi output QRini ishlatadi. |
| A → B → C | R1 → A1 → R2 | R2 | [CR-WIP-022](../operations/04-wip.md#cr-wip-022) | CONDITIONAL | NOT_COVERED | Har keyingi actor oldingi output QRini ishlatadi. |
| A → B → A | D1 → A1 → D1 | D1 | [CR-VOID-011](../operations/04-wip.md#cr-void-011) | DENIED | PARTIALLY_COVERED | Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. |
| A → B → C | D1 → A1 → D2 | D2 | [CR-VOID-012](../operations/04-wip.md#cr-void-012) | DENIED | PARTIALLY_COVERED | Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. |
| A → B → C | D1 → A1 → G1 | G1 | [CR-VOID-013](../operations/04-wip.md#cr-void-013) | DENIED | PARTIALLY_COVERED | Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. |
| A → B → C | G1 → A1 → D1 | D1 | [CR-VOID-014](../operations/04-wip.md#cr-void-014) | DENIED | PARTIALLY_COVERED | Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. |
| A → B → A | G1 → A1 → G1 | G1 | [CR-VOID-015](../operations/04-wip.md#cr-void-015) | DENIED | PARTIALLY_COVERED | Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. |
| A → B → C | G1 → A1 → G2 | G2 | [CR-VOID-016](../operations/04-wip.md#cr-void-016) | DENIED | PARTIALLY_COVERED | Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-MERGE-013](../operations/04-wip.md#cr-merge-013) | DENIED | NOT_COVERED | aparatchi#1 session hamda avvalgi claimni birgalikda egallamagan. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-MERGE-014](../operations/04-wip.md#cr-merge-014) | DENIED | NOT_COVERED | aparatchi#1 session hamda avvalgi claimni birgalikda egallamagan. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-MERGE-015](../operations/04-wip.md#cr-merge-015) | DENIED | NOT_COVERED | aparatchi#2 session hamda avvalgi claimni birgalikda egallamagan. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-REMAINDER-007](../operations/04-wip.md#cr-remainder-007) | CONDITIONAL | NOT_COVERED | Manba egaligi va apparat tekshiruvi bor. Boshqa smena xodimi rasmiylashtirishi biznesda aniqlashtiriladi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-REMAINDER-008](../operations/04-wip.md#cr-remainder-008) | CONDITIONAL | NOT_COVERED | Manba egaligi va apparat tekshiruvi bor. Boshqa smena xodimi rasmiylashtirishi biznesda aniqlashtiriladi. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-PASSPORT-019](../operations/04-wip.md#cr-passport-019) | CONDITIONAL | NOT_COVERED | Parent bir nechta bo‘lsa ham haqiqiy avlodlar va barcha saqlangan bog‘lanishlar ajratiladi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-PASSPORT-020](../operations/04-wip.md#cr-passport-020) | CONDITIONAL | NOT_COVERED | Parent bir nechta bo‘lsa ham haqiqiy avlodlar va barcha saqlangan bog‘lanishlar ajratiladi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-CORRECT-018](../operations/04-wip.md#cr-correct-018) | DENIED | NOT_COVERED | History egasi ham InUse batchni o‘zgartirmaydi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-CORRECT-019](../operations/04-wip.md#cr-correct-019) | DENIED | NOT_COVERED | History egasi ham InUse batchni o‘zgartirmaydi. |

## Tayyorlov va bichim

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | T1 → D1 → T2 | T2 | [CR-TEAM-002](../operations/05-tayyorlov-va-bichim.md#cr-team-002) | ALLOWED | COVERED | T2 yangi ro‘yxatda meros ishchilarni ko‘radi. |
| A → B → A | T1 → D1 → T1 | T1 | [CR-TEAM-003](../operations/05-tayyorlov-va-bichim.md#cr-team-003) | ALLOWED | COVERED | Sobiq master uchun eski ro‘yxat bo‘sh qaytadi. |
| A → B → A | I1 → D1 → I1 | I1 | [CR-TEAM-014](../operations/05-tayyorlov-va-bichim.md#cr-team-014) | CONDITIONAL | NOT_COVERED | Yangi a’zolikda apparatus meros bo‘lmaydi. |
| A → B → A | I1 → T1 → I1 | T1 | [CR-TEAM-016](../operations/05-tayyorlov-va-bichim.md#cr-team-016) | CONDITIONAL | NOT_COVERED | Sozlangan kesim va faol a’zolik shart. |
| A → B → A | T1 → I1 → T1 | T1 | [CR-TEAM-017](../operations/05-tayyorlov-va-bichim.md#cr-team-017) | CONDITIONAL | NOT_COVERED | Sozlangan kesim va faol a’zolik shart. |
| A → B → C | T1 → D1 → T2 | T2 | [CR-WORKER-003](../operations/05-tayyorlov-va-bichim.md#cr-worker-003) | DENIED | COVERED | Voris bo‘lish loginni ko‘rish uchun yetmaydi. |
| A → B → C | I1 → T1 → I2 | I2 | [CR-CUTQUEUE-005](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-005) | DENIED | PARTIALLY_COVERED | Band apparat sabab boshqa ishga 409. Navbatning tasdiqlangan o‘zgarishi saqlanadi. |
| A → B → A | I1 → T1 → I1 | I1 | [CR-CUTQUEUE-006](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-006) | DENIED | PARTIALLY_COVERED | Band apparat sabab boshqa ishga 409. Navbatning tasdiqlangan o‘zgarishi saqlanadi. |
| A → B → C | T1 → I1 → I2 | I2 | [CR-CUTSTART-004](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-004) | DENIED | COVERED | Faqat g‘olibning yozuvi qoladi. I2 403. |
| A → B → C | I1 → T1 → I2 | I2 | [CR-CUTPAUSE-003](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-003) | DENIED | NOT_COVERED | Worker_id almashish yo‘li yo‘q. |
| A → B → A | I1 → T1 → I1 | I1 | [CR-CUTCTRL-005](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-005) | ALLOWED | COVERED | tayyorlov_ishchisi#1 valid rulonlarni yechadi. |
| A → B → A | T1 → I1 → T1 | T1 | [CR-CUTCTRL-006](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-006) | ALLOWED | COVERED | tayyorlov_masteri#1 Unfreeze beradi. |
| A → B → C | I1 → T1 → I2 | I2 | [CR-CUTCTRL-007](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-007) | DENIED | NOT_COVERED | Faqat egasi rulonni yechadi. |
| A → B → A | I1 → T1 → I1 | I1 | [CR-CUTCTRL-010](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-010) | CONDITIONAL | NOT_COVERED | I1 yechmaguncha so‘rov ochiq. |
| A → B → C | T1 → D1 → T2 | T2 | [CR-CUTCTRL-011](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-011) | ALLOWED | NOT_COVERED | Qulf team bilan tekshiriladi. |

## Tayyorlov materiali

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | T1 → D1 → T1 | T1 | [CR-RESP-002](../operations/06-tayyorlov-materiali.md#cr-resp-002) | DENIED | PARTIALLY_COVERED | Eski scope yaramaydi. |
| A → B → C | T1 → D1 → T2 | T2 | [CR-RESP-003](../operations/06-tayyorlov-materiali.md#cr-resp-003) | CONDITIONAL | PARTIALLY_COVERED | T2 uchun mos qatlam kerak. T1 tarixi ko‘chirilmaydi. |
| A → B → A | D1 → T1 → D1 | D1 | [CR-RESP-010](../operations/06-tayyorlov-materiali.md#cr-resp-010) | ALLOWED | PARTIALLY_COVERED | Scope o‘zgarishi snapshotga olib keladi. |
| A → B → C | W1 → T1 → T2 | T2 | [CR-PRECEIPT-008](../operations/06-tayyorlov-materiali.md#cr-preceipt-008) | CONDITIONAL | NOT_COVERED | T2 uchun qolgan mos lot yoki avvalgi o‘z receipt i kerak. |
| A → B → A | T1 → D1 → T1 | T1 | [CR-PCONSUME-006](../operations/06-tayyorlov-materiali.md#cr-pconsume-006) | DENIED | PARTIALLY_COVERED | Yangi sarf scope tekshiruvidan o‘tmaydi. |
| A → B → C | T1 → D1 → T2 | T2 | [CR-PREVERSE-003](../operations/06-tayyorlov-materiali.md#cr-preverse-003) | DENIED | NOT_COVERED | receipt.owner_ref eski T1 ga tegishli. Jamoa meros bo‘lsa ham kirim boshqa. |
| A → B → A | T1 → P1 → T1 | T1 | [CR-PREVERSE-005](../operations/06-tayyorlov-materiali.md#cr-preverse-005) | DENIED | NOT_COVERED | Keyingi bog‘lanish mavjudligi yetarli. |
| A → B → A | T1 → H1 → T1 | T1 | [CR-PREVERSE-006](../operations/06-tayyorlov-materiali.md#cr-preverse-006) | DENIED | NOT_COVERED | Keyingi bog‘lanish mavjudligi yetarli. |
| A → B → A | T1 → A1 → T1 | T1 | [CR-PREVERSE-007](../operations/06-tayyorlov-materiali.md#cr-preverse-007) | DENIED | NOT_COVERED | Keyingi bog‘lanish mavjudligi yetarli. |
| A → B → A | T1 → I1 → T1 | T1 | [CR-PREVERSE-008](../operations/06-tayyorlov-materiali.md#cr-preverse-008) | DENIED | NOT_COVERED | Keyingi bog‘lanish mavjudligi yetarli. |
| A → B → A | T1 → D1 → T1 | T1 | [CR-FORMULA-010](../operations/06-tayyorlov-materiali.md#cr-formula-010) | CONDITIONAL | PARTIALLY_COVERED | Yangi tanlov mas’uliyatga bog‘liq. Tarix saqlanadi. |
| A → B → A | T1 → D1 → T1 | T1 | [CR-FPRINT-004](../operations/06-tayyorlov-materiali.md#cr-fprint-004) | DENIED | NOT_COVERED | Orderda mas’uliyat yo‘q. |
| A → B → A | T1 → I1 → T1 | T1 | [CR-FPRINT-005](../operations/06-tayyorlov-materiali.md#cr-fprint-005) | CONDITIONAL | PARTIALLY_COVERED | Avvalgi I job plan nusxasi saqlanadi. |
| A → B → A | T1 → H1 → T1 | T1 | [CR-PJOURNAL-004](../operations/06-tayyorlov-materiali.md#cr-pjournal-004) | ALLOWED | PARTIALLY_COVERED | Jurnal original event bo‘yicha. |
| A → B → A | T1 → P1 → T1 | T1 | [CR-PJOURNAL-005](../operations/06-tayyorlov-materiali.md#cr-pjournal-005) | ALLOWED | PARTIALLY_COVERED | Jurnal original event bo‘yicha. |
| A → B → C | T1 → D1 → T2 | T2 | [CR-PJOURNAL-006](../operations/06-tayyorlov-materiali.md#cr-pjournal-006) | ALLOWED | NOT_COVERED | Jurnal owner_ref saqlanadi. Eski T1 yozuvi T2 ning o‘z jurnaliga o‘tmaydi. |
| A → B → A | T1 → P1 → T1 | T1 | [CR-NOTES-009](../operations/06-tayyorlov-materiali.md#cr-notes-009) | DENIED | PARTIALLY_COVERED | Stale write. |
| A → B → A | P1 → T1 → P1 | P1 | [CR-NOTES-010](../operations/06-tayyorlov-materiali.md#cr-notes-010) | DENIED | PARTIALLY_COVERED | Stale write. |

## Rulon kesish

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | T1 → I1 → I2 | I2 | [CR-GUIDED-003](../operations/07-rulon-kesish.md#cr-guided-003) | ALLOWED | COVERED | Har bir ishchining tarixi va kunligi alohida. |
| A → B → A | I1 → T1 → I1 | I1 | [CR-GUIDED-005](../operations/07-rulon-kesish.md#cr-guided-005) | CONDITIONAL | NOT_COVERED | Amaldagi apparat va retained master hal qiladi. |
| A → B → A | I1 → I2 → I1 | I1 | [CR-GUIDED-014](../operations/07-rulon-kesish.md#cr-guided-014) | DENIED | NOT_COVERED | Layout tugagan, qayta split o‘tmaydi. |
| A → B → A | I1 → I2 → I1 | I1 | [CR-SPLITQR-005](../operations/07-rulon-kesish.md#cr-splitqr-005) | DENIED | PARTIALLY_COVERED | tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi. |
| A → B → A | I1 → T1 → I1 | I1 | [CR-SPLITQR-008](../operations/07-rulon-kesish.md#cr-splitqr-008) | ALLOWED | NOT_COVERED | Saved yo‘li joriy jamoa, apparat va omborni qayta yuklamaydi. |

## Material topshirish

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → P1 → A1 | A1 | [CR-ALERT-005](../operations/08-material-topshirish.md#cr-alert-005) | ALLOWED | PARTIALLY_COVERED | Birinchi urinishda yozilgan xabarlar qolishi mumkin, qayta urinish nusxa yaratmaydi. |
| A → B → A | P1 → A1 → P1 | P1 | [CR-UNLINK-026](../operations/08-material-topshirish.md#cr-unlink-026) | DENIED | NOT_COVERED | Avvalgi assignment va sarf saqlanadi. |
| A → B → A | P1 → R1 → P1 | P1 | [CR-UNLINK-027](../operations/08-material-topshirish.md#cr-unlink-027) | DENIED | NOT_COVERED | Avvalgi assignment va sarf saqlanadi. |
| A → B → A | T1 → A1 → T1 | T1 | [CR-UNLINK-028](../operations/08-material-topshirish.md#cr-unlink-028) | DENIED | NOT_COVERED | Avvalgi assignment va sarf saqlanadi. |
| A → B → C | D1 → A1 → G1 | G1 | [CR-UNLINK-029](../operations/08-material-topshirish.md#cr-unlink-029) | DENIED | NOT_COVERED | Avvalgi assignment va sarf saqlanadi. |
| A → B → C | P1 → G1 → A1 | A1 | [CR-DELIVERY-013](../operations/08-material-topshirish.md#cr-delivery-013) | DENIED | PARTIALLY_COVERED | Joy almashmasin. |
| A → B → C | Q1 → D1 → A1 | A1 | [CR-DELIVERY-014](../operations/08-material-topshirish.md#cr-delivery-014) | DENIED | PARTIALLY_COVERED | Joy almashmasin. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-INTAKE-018](../operations/08-material-topshirish.md#cr-intake-018) | CONDITIONAL | NOT_COVERED | Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-INTAKE-019](../operations/08-material-topshirish.md#cr-intake-019) | CONDITIONAL | NOT_COVERED | Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-INTAKE-020](../operations/08-material-topshirish.md#cr-intake-020) | CONDITIONAL | NOT_COVERED | Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. |
| A → B → A | R1 → R2 → R1 | R1 | [CR-INTAKE-021](../operations/08-material-topshirish.md#cr-intake-021) | CONDITIONAL | NOT_COVERED | Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-INTAKE-022](../operations/08-material-topshirish.md#cr-intake-022) | DENIED | NOT_COVERED | Qabul qilinmaydi. |
| A → B → A | R1 → D1 → R1 | R1 | [CR-INTAKE-023](../operations/08-material-topshirish.md#cr-intake-023) | DENIED | NOT_COVERED | Qabul qilinmaydi. |
| A → B → A | A1 → P1 → A1 | A1 | [CR-REQUEST-012](../operations/08-material-topshirish.md#cr-request-012) | CONDITIONAL | NOT_COVERED | Terminal holat ko‘rinadi. Cancel allaqachon qabul qilingan qarorni qaytarmasin. |
| A → B → C | A1 → D1 → P1 | D1+P1 | [CR-REQUEST-013](../operations/08-material-topshirish.md#cr-request-013) | CONDITIONAL | COVERED | Ikkalasi bitta yakuniy javobni oladi. |
| A → B → C | A1 → G1 → P1 | P1 | [CR-REQUEST-014](../operations/08-material-topshirish.md#cr-request-014) | CONDITIONAL | NOT_COVERED | Ikkinchi qaror terminal holatni qaytaradi. |
| A → B → C | A1 → P1 → G1 | G1 | [CR-REQUEST-015](../operations/08-material-topshirish.md#cr-request-015) | CONDITIONAL | NOT_COVERED | Ikkinchi qaror terminal holatni qaytaradi. |
| A → B → C | A1 → P1 → D1 | D1 | [CR-REQUEST-016](../operations/08-material-topshirish.md#cr-request-016) | CONDITIONAL | NOT_COVERED | Ikkinchi qaror terminal holatni qaytaradi. |
| A → B → C | A1 → D1 → D2 | D2 | [CR-REQUEST-017](../operations/08-material-topshirish.md#cr-request-017) | CONDITIONAL | NOT_COVERED | Ikkinchi qaror terminal holatni qaytaradi. |
| A → B → C | A1 → G1 → G2 | G2 | [CR-REQUEST-018](../operations/08-material-topshirish.md#cr-request-018) | CONDITIONAL | NOT_COVERED | Ikkinchi qaror terminal holatni qaytaradi. |
| A → B → C | A1 → P1 → D1 | D1 | [CR-REQUEST-019](../operations/08-material-topshirish.md#cr-request-019) | CONDITIONAL | NOT_COVERED | So‘rov stale bo‘lib saqlanishi mumkin. Bu ruxsat radidan farqli terminal o‘zgarish. |
| A → B → B | A1 → P1 → P1 | P1 | [CR-REQUEST-020](../operations/08-material-topshirish.md#cr-request-020) | CONDITIONAL | NOT_COVERED | So‘rov stale bo‘lib saqlanishi mumkin. Bu ruxsat radidan farqli terminal o‘zgarish. |
| A → B → A | A1 → P1 → A1 | A1 | [CR-SELFUSE-006](../operations/08-material-topshirish.md#cr-selfuse-006) | DENIED | PARTIALLY_COVERED | Eski placement bekor. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-SELFUSE-007](../operations/08-material-topshirish.md#cr-selfuse-007) | DENIED | PARTIALLY_COVERED | Stale ruxsat o‘tmaydi. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-SELFUSE-008](../operations/08-material-topshirish.md#cr-selfuse-008) | DENIED | PARTIALLY_COVERED | Stale ruxsat o‘tmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-LAYER-005](../operations/08-material-topshirish.md#cr-layer-005) | CONDITIONAL | NOT_COVERED | Avvalgi revision dagi barcode, counter va actor_ref bir xil bo‘lsa faqat o‘qish. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-LAYER-006](../operations/08-material-topshirish.md#cr-layer-006) | ALLOWED | NOT_COVERED | can_close da frozen taqiqlanmagan. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-LAYER-007](../operations/08-material-topshirish.md#cr-layer-007) | ALLOWED | NOT_COVERED | can_close da frozen taqiqlanmagan. |

## Partiya va metallash

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | P1 → P2 → P1 | P1 | [CR-PRINT-024](../operations/09-partiya-va-metallash.md#cr-print-024) | CONDITIONAL | NOT_COVERED | Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. |
| A → B → A | T1 → T2 → T1 | T1 | [CR-PRINT-025](../operations/09-partiya-va-metallash.md#cr-print-025) | CONDITIONAL | NOT_COVERED | Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. |
| A → B → A | P1 → T1 → P1 | P1 | [CR-PRINT-026](../operations/09-partiya-va-metallash.md#cr-print-026) | CONDITIONAL | NOT_COVERED | Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. |
| A → B → A | T1 → P1 → T1 | T1 | [CR-PRINT-027](../operations/09-partiya-va-metallash.md#cr-print-027) | CONDITIONAL | NOT_COVERED | Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. |

## Boyoq va chiqindi

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | A1 → B1 → B2 | B2 | [CR-PAINTDONE-005](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-005) | ALLOWED | NOT_COVERED | UPDATE 0 qator, ayni completed qaytadi. |
| A → B → A | A1 → B1 → A1 | A1 | [CR-PAINTDONE-006](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-006) | DENIED | NOT_COVERED | Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-WENTRY-003](../operations/10-boyoq-va-chiqindi.md#cr-wentry-003) | ALLOWED | COVERED | A1 o‘z pending ini shu cycle ga qo‘shadi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-BINSWAP-003](../operations/10-boyoq-va-chiqindi.md#cr-binswap-003) | DENIED | COVERED | Yangi sikl egasi boshqa. Retry konflikti. |
| A → B → C | A1 → A2 → C1 | C1 | [CR-WEIGH-005](../operations/10-boyoq-va-chiqindi.md#cr-weigh-005) | CONDITIONAL | NOT_COVERED | C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. |
| A → B → A | A1 → C1 → A1 | A1 | [CR-WEIGH-014](../operations/10-boyoq-va-chiqindi.md#cr-weigh-014) | DENIED | NOT_COVERED | Aktiv sikl yoki berilgan apparat qabul vakolati bermaydi. |
| A → B → C | A1 → C1 → A2 | A2 | [CR-BINRESET-005](../operations/10-boyoq-va-chiqindi.md#cr-binreset-005) | CONDITIONAL | PARTIALLY_COVERED | Oldingi sikl qayta ochilmaydi. |
| A → B → C | C1 → C2 → A1 | A1 | [CR-BINRESET-006](../operations/10-boyoq-va-chiqindi.md#cr-binreset-006) | CONDITIONAL | PARTIALLY_COVERED | Oldingi sikl qayta ochilmaydi. |

## Qolip

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | Q1 → A1 → A2 | A2 | [CR-TOOLSTART-008](../operations/11-qolip.md#cr-toolstart-008) | DENIED | PARTIALLY_COVERED | To‘plam yo‘q yoki boshqa egada. |
| A → B → C | A1 → Q1 → A2 | A2 | [CR-TOOLSTART-009](../operations/11-qolip.md#cr-toolstart-009) | DENIED | PARTIALLY_COVERED | To‘plam yo‘q yoki boshqa egada. |
| A → B → A | A1 → Q1 → A1 | A1 | [CR-TOOLSTART-010](../operations/11-qolip.md#cr-toolstart-010) | DENIED | PARTIALLY_COVERED | Butun mahsulot bloklanadi. |
| A → B → A | A1 → Q1 → A1 | A1 | [CR-TOOLBACK-017](../operations/11-qolip.md#cr-toolback-017) | CONDITIONAL | NOT_COVERED | Eski snapshotdagi barcha code, size, color, set va extension mosligi tekshiriladi. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-TOOLBACK-018](../operations/11-qolip.md#cr-toolback-018) | CONDITIONAL | NOT_COVERED | Eski snapshotdagi barcha code, size, color, set va extension mosligi tekshiriladi. |
| A → B → C | A1 → Q1 → A2 | A2 | [CR-TOOLBACK-019](../operations/11-qolip.md#cr-toolback-019) | CONDITIONAL | NOT_COVERED | Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-TOOLBACK-020](../operations/11-qolip.md#cr-toolback-020) | CONDITIONAL | NOT_COVERED | Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-TOOLBACK-022](../operations/11-qolip.md#cr-toolback-022) | DENIED | PARTIALLY_COVERED | A1 egalikni chetlab o‘tolmaydi. |
| A → B → C | Q1 → D1 → A1 | A1 | [CR-TOOLSET-015](../operations/11-qolip.md#cr-toolset-015) | DENIED | PARTIALLY_COVERED | Eskirgan fingerprint. |
| A → B → C | Q1 → Q2 → A1 | A1 | [CR-TOOLSET-016](../operations/11-qolip.md#cr-toolset-016) | DENIED | PARTIALLY_COVERED | Eskirgan fingerprint. |
| A → B → C | Q1 → Q2 → A1 | A1 | [CR-REWORK-012](../operations/11-qolip.md#cr-rework-012) | DENIED | PARTIALLY_COVERED | Butun muqobil to‘plam ham qabul qilinmaydi. |
| A → B → A | Q1 → A1 → Q1 | Q1 | [CR-REWORK-013](../operations/11-qolip.md#cr-rework-013) | CONDITIONAL | NOT_COVERED | Faqat birinchi haqiqiy ishlab chiqarish hissasi. O‘quv, takror va keyingi WIP harakati yangi hissa bermaydi. |
| A → B → C | Q1 → A1 → Q2 | Q2 | [CR-REWORK-014](../operations/11-qolip.md#cr-rework-014) | CONDITIONAL | NOT_COVERED | Faqat birinchi haqiqiy ishlab chiqarish hissasi. O‘quv, takror va keyingi WIP harakati yangi hissa bermaydi. |

## Paddon

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | A1 → D1 → A2 | A2 | [CR-PALLET-004](../operations/12-paddon.md#cr-pallet-004) | ALLOWED | COVERED | A2 A1 paddonini ko‘radi. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-PALLET-005](../operations/12-paddon.md#cr-pallet-005) | DENIED | COVERED | Avval ochilgan detail qayta yuklanganda 404. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-PALPOLICY-013](../operations/12-paddon.md#cr-palpolicy-013) | CONDITIONAL | PARTIALLY_COVERED | Joriy bayroqlarni yangi so‘rovda o‘qish kerak. |
| A → B → C | G1 → R1 → A1 | A1 | [CR-PALPOLICY-014](../operations/12-paddon.md#cr-palpolicy-014) | CONDITIONAL | PARTIALLY_COVERED | Joriy bayroqlarni yangi so‘rovda o‘qish kerak. |
| A → B → C | R1 → D1 → A1 | A1 | [CR-PALPOLICY-015](../operations/12-paddon.md#cr-palpolicy-015) | CONDITIONAL | PARTIALLY_COVERED | Joriy bayroqlarni yangi so‘rovda o‘qish kerak. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-ACTIVEPAL-018](../operations/12-paddon.md#cr-activepal-018) | DENIED | NOT_COVERED | Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-ACTIVEPAL-019](../operations/12-paddon.md#cr-activepal-019) | DENIED | NOT_COVERED | Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-ACTIVEPAL-020](../operations/12-paddon.md#cr-activepal-020) | DENIED | NOT_COVERED | Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-ACTIVEPAL-021](../operations/12-paddon.md#cr-activepal-021) | DENIED | NOT_COVERED | Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-PALITEM-025](../operations/12-paddon.md#cr-palitem-025) | CONDITIONAL | PARTIALLY_COVERED | Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-PALITEM-026](../operations/12-paddon.md#cr-palitem-026) | CONDITIONAL | PARTIALLY_COVERED | Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-PALITEM-027](../operations/12-paddon.md#cr-palitem-027) | CONDITIONAL | PARTIALLY_COVERED | Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-PALMOVE-030](../operations/12-paddon.md#cr-palmove-030) | CONDITIONAL | NOT_COVERED | Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-PALMOVE-031](../operations/12-paddon.md#cr-palmove-031) | CONDITIONAL | NOT_COVERED | Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-PALMOVE-032](../operations/12-paddon.md#cr-palmove-032) | CONDITIONAL | NOT_COVERED | Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-PALNEXT-008](../operations/12-paddon.md#cr-palnext-008) | DENIED | PARTIALLY_COVERED | Eski successorni qaytarmaslik. |
| A → B → C | A1 → R1 → A2 | A2 | [CR-PALNEXT-009](../operations/12-paddon.md#cr-palnext-009) | DENIED | PARTIALLY_COVERED | Eski successorni qaytarmaslik. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-UNSEAL-003](../operations/12-paddon.md#cr-unseal-003) | ALLOWED | COVERED | A2 can_unlock ko‘radi va ochadi. |
| A → B → A | A1 → W1 → A1 | A1 | [CR-UNSEAL-017](../operations/12-paddon.md#cr-unseal-017) | DENIED | PARTIALLY_COVERED | Qabuldan so‘ng hech qanday free movement yordam bermaydi. |
| A → B → A | R1 → W1 → R1 | R1 | [CR-UNSEAL-018](../operations/12-paddon.md#cr-unseal-018) | DENIED | PARTIALLY_COVERED | Qabuldan so‘ng hech qanday free movement yordam bermaydi. |
| A → B → C | A1 → A2 → W1 | W1 | [CR-PALKG-013](../operations/12-paddon.md#cr-palkg-013) | CONDITIONAL | PARTIALLY_COVERED | Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. |
| A → B → C | R1 → R2 → W1 | W1 | [CR-PALKG-014](../operations/12-paddon.md#cr-palkg-014) | CONDITIONAL | PARTIALLY_COVERED | Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. |
| A → B → C | A1 → R1 → W1 | W1 | [CR-PALKG-015](../operations/12-paddon.md#cr-palkg-015) | CONDITIONAL | PARTIALLY_COVERED | Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. |
| A → B → C | R1 → A1 → W1 | W1 | [CR-PALKG-016](../operations/12-paddon.md#cr-palkg-016) | CONDITIONAL | PARTIALLY_COVERED | Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. |
| A → B → A | A1 → W1 → A1 | A1 | [CR-PALKG-017](../operations/12-paddon.md#cr-palkg-017) | CONDITIONAL | PARTIALLY_COVERED | Qabuldagi vazn keyingi hisoblash tarixidan mustaqil saqlanishi kerak. |
| A → B → A | R1 → W1 → R1 | R1 | [CR-PALKG-018](../operations/12-paddon.md#cr-palkg-018) | CONDITIONAL | PARTIALLY_COVERED | Qabuldagi vazn keyingi hisoblash tarixidan mustaqil saqlanishi kerak. |
| A → B → C | A1 → R1 → W1 | W1 | [CR-PALIN-003](../operations/12-paddon.md#cr-palin-003) | CONDITIONAL | NOT_COVERED | Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. |
| A → B → C | R1 → A1 → W1 | W1 | [CR-PALIN-004](../operations/12-paddon.md#cr-palin-004) | CONDITIONAL | NOT_COVERED | Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. |
| A → B → C | A1 → R1 → W1 | W1 | [CR-PALIN-010](../operations/12-paddon.md#cr-palin-010) | DENIED | PARTIALLY_COVERED | Butun to‘plam rad, qisman kirim bo‘lmasin. |
| A → B → A | A1 → W1 → A1 | A1 | [CR-PALIN-013](../operations/12-paddon.md#cr-palin-013) | DENIED | PARTIALLY_COVERED | A’zolik va muhr endi o‘zgarmaydi. |
| A → B → A | R1 → W1 → R1 | R1 | [CR-PALIN-014](../operations/12-paddon.md#cr-palin-014) | DENIED | PARTIALLY_COVERED | A’zolik va muhr endi o‘zgarmaydi. |
| A → B → C | R1 → W1 → A1 | A1 | [CR-PALIN-015](../operations/12-paddon.md#cr-palin-015) | DENIED | PARTIALLY_COVERED | A’zolik va muhr endi o‘zgarmaydi. |
| A → B → C | A1 → R1 → W1 | W1 | [CR-SINGLEIN-005](../operations/12-paddon.md#cr-singlein-005) | DENIED | PARTIALLY_COVERED | Eski token bo‘yicha yozilmaydi. |
| A → B → C | R1 → A1 → W1 | W1 | [CR-SINGLEIN-006](../operations/12-paddon.md#cr-singlein-006) | DENIED | PARTIALLY_COVERED | Eski token bo‘yicha yozilmaydi. |
| A → B → A | T1 → I1 → T1 | T1 | [CR-PACK-011](../operations/12-paddon.md#cr-pack-011) | CONDITIONAL | NOT_COVERED | I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. |
| A → B → C | I1 → T1 → P1 | P1 | [CR-PACK-012](../operations/12-paddon.md#cr-pack-012) | CONDITIONAL | NOT_COVERED | I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. |
| A → B → A | P1 → T1 → P1 | P1 | [CR-UNPACK-010](../operations/12-paddon.md#cr-unpack-010) | DENIED | NOT_COVERED | Eski qoldiq qiymatida qayta yozish rad etilishi kerak. |
| A → B → A | T1 → P1 → T1 | T1 | [CR-UNPACK-011](../operations/12-paddon.md#cr-unpack-011) | DENIED | NOT_COVERED | Eski qoldiq qiymatida qayta yozish rad etilishi kerak. |
| A → B → A | P1 → T1 → P1 | P1 | [CR-RAWLABEL-008](../operations/12-paddon.md#cr-rawlabel-008) | ALLOWED | COVERED | Yot urinish P1 ning lockini egallamagan. |

## Hisobot

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → A2 → A1 | A1 | [CR-BOSREPORT-010](../operations/13-hisobot.md#cr-bosreport-010) | CONDITIONAL | NOT_COVERED | Faqat waste va bo‘yoq qoldig‘i bilan legacy output o‘lchovini ajratish shart. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-BOSREPORT-011](../operations/13-hisobot.md#cr-bosreport-011) | CONDITIONAL | NOT_COVERED | Faqat waste va bo‘yoq qoldig‘i bilan legacy output o‘lchovini ajratish shart. |
| A → B → A | A1 → G1 → A1 | A1 | [CR-LAMSHIFT-010](../operations/13-hisobot.md#cr-lamshift-010) | DENIED | NOT_COVERED | FreezeRequested yoki Frozen. Eski commitni o‘qish bundan alohida. |
| A → B → C | A1 → D1 → A2 | A2 | [CR-LAMSHIFT-011](../operations/13-hisobot.md#cr-lamshift-011) | DENIED | NOT_COVERED | FreezeRequested yoki Frozen. Eski commitni o‘qish bundan alohida. |
| A → B → A | A1 → A2 → A1 | A1 | [CR-LAMSHIFT-012](../operations/13-hisobot.md#cr-lamshift-012) | DENIED | NOT_COVERED | lamination_astatka_shift_closed tekshiriladi. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-LAMSHIFT-013](../operations/13-hisobot.md#cr-lamshift-013) | DENIED | NOT_COVERED | lamination_astatka_shift_closed tekshiriladi. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-LABELSET-008](../operations/13-hisobot.md#cr-labelset-008) | CONDITIONAL | PARTIALLY_COVERED | Joriy bayroq bo‘yicha chop va mustaqil hisobot tekshiriladi. |
| A → B → C | A1 → G1 → A2 | A2 | [CR-LABELSET-009](../operations/13-hisobot.md#cr-labelset-009) | CONDITIONAL | PARTIALLY_COVERED | Joriy bayroq bo‘yicha chop va mustaqil hisobot tekshiriladi. |
| A → B → C | A1 → A2 → D1 | D1 | [CR-ARCHIVE-008](../operations/13-hisobot.md#cr-archive-008) | ALLOWED | COVERED | Admin bitta yopilgan order, 8 log, closed_by_ref oxirgi laminatorni ko‘radi. |

## Inventar

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | P1 → D1 → P1 | P1 | [CR-WHASSIGN-033](../operations/14-inventar.md#cr-whassign-033) | DENIED | PARTIALLY_COVERED | Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. |
| A → B → A | Q1 → G1 → Q1 | Q1 | [CR-WHASSIGN-034](../operations/14-inventar.md#cr-whassign-034) | DENIED | PARTIALLY_COVERED | Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. |
| A → B → A | T1 → D1 → T1 | T1 | [CR-WHASSIGN-035](../operations/14-inventar.md#cr-whassign-035) | DENIED | PARTIALLY_COVERED | Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. |
| A → B → A | W1 → D1 → W1 | W1 | [CR-WHASSIGN-036](../operations/14-inventar.md#cr-whassign-036) | DENIED | PARTIALLY_COVERED | Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. |
| A → B → A | P1 → Q1 → P1 | P1 | [CR-PLACE-030](../operations/14-inventar.md#cr-place-030) | CONDITIONAL | NOT_COVERED | Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. |
| A → B → A | Q1 → P1 → Q1 | Q1 | [CR-PLACE-031](../operations/14-inventar.md#cr-place-031) | CONDITIONAL | NOT_COVERED | Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. |
| A → B → C | P1 → D1 → Q1 | Q1 | [CR-PLACE-032](../operations/14-inventar.md#cr-place-032) | CONDITIONAL | NOT_COVERED | Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. |
| A → B → A | P1 → Q1 → P1 | P1 | [CR-TRANSIT-029](../operations/14-inventar.md#cr-transit-029) | ALLOWED | COVERED | Jo‘natuvchi o‘z rezervini bitta marta dispatch qiladi. |
| A → B → A | T1 → T2 → T1 | T1 | [CR-TRANSIT-030](../operations/14-inventar.md#cr-transit-030) | ALLOWED | COVERED | Jo‘natuvchi o‘z rezervini bitta marta dispatch qiladi. |
| A → B → A | Q1 → P1 → Q1 | Q1 | [CR-TRANSIT-031](../operations/14-inventar.md#cr-transit-031) | ALLOWED | COVERED | Jo‘natuvchi o‘z rezervini bitta marta dispatch qiladi. |
| A → B → A → B | P1 → Q1 → P1 → Q1 | Q1 | [CR-TRANSIT-032](../operations/14-inventar.md#cr-transit-032) | ALLOWED | COVERED | 25 kg, custody Qolip ombor. |
| A → B → A → B | T1 → T2 → T1 → T2 | T2 | [CR-TRANSIT-033](../operations/14-inventar.md#cr-transit-033) | ALLOWED | COVERED | Yakuniy receive ham 200. |
| A → B → C | P1 → Q1 → Q2 | Q2 | [CR-TRANSIT-034](../operations/14-inventar.md#cr-transit-034) | CONDITIONAL | NOT_COVERED | Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. |
| A → B → C | T1 → T2 → T3 | T3 | [CR-TRANSIT-035](../operations/14-inventar.md#cr-transit-035) | CONDITIONAL | NOT_COVERED | Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. |
| A → B → C | P1 → Q1 → D1 | D1 | [CR-TRANSIT-036](../operations/14-inventar.md#cr-transit-036) | CONDITIONAL | NOT_COVERED | Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. |
| A → B → C | T1 → P1 → G1 | G1 | [CR-TRANSIT-037](../operations/14-inventar.md#cr-transit-037) | CONDITIONAL | NOT_COVERED | Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. |
| A → B → A | Q1 → P1 → Q1 | Q1 | [CR-TRANSIT-038](../operations/14-inventar.md#cr-transit-038) | DENIED | NOT_COVERED | Maqsad vakolati va InTransit yo‘q. |
| A → B → A | P1 → Q1 → P1 | P1 | [CR-TRANSIT-039](../operations/14-inventar.md#cr-transit-039) | DENIED | NOT_COVERED | Maqsad vakolati va InTransit yo‘q. |
| A → B → A | T1 → T2 → T1 | T1 | [CR-TRANSIT-040](../operations/14-inventar.md#cr-transit-040) | DENIED | NOT_COVERED | Maqsad vakolati va InTransit yo‘q. |
| A → B → A | P1 → Q1 → P1 | P1 | [CR-TRANSVOID-015](../operations/14-inventar.md#cr-transvoid-015) | CONDITIONAL | PARTIALLY_COVERED | Source boshqaruvi va ayni rezerv shart. |
| A → B → A | T1 → T2 → T1 | T1 | [CR-TRANSVOID-016](../operations/14-inventar.md#cr-transvoid-016) | CONDITIONAL | PARTIALLY_COVERED | Source boshqaruvi va ayni rezerv shart. |
| A → B → A | Q1 → P1 → Q1 | Q1 | [CR-TRANSVOID-017](../operations/14-inventar.md#cr-transvoid-017) | CONDITIONAL | PARTIALLY_COVERED | Source boshqaruvi va ayni rezerv shart. |
| A → B → A | P1 → Q1 → P1 | P1 | [CR-TRANSVOID-018](../operations/14-inventar.md#cr-transvoid-018) | DENIED | PARTIALLY_COVERED | Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. |
| A → B → A | T1 → T2 → T1 | T1 | [CR-TRANSVOID-019](../operations/14-inventar.md#cr-transvoid-019) | DENIED | PARTIALLY_COVERED | Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. |
| A → B → A | Q1 → P1 → Q1 | Q1 | [CR-TRANSVOID-020](../operations/14-inventar.md#cr-transvoid-020) | DENIED | PARTIALLY_COVERED | Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. |
| A → B → C | P1 → Q1 → D1 | D1 | [CR-TRANSVOID-021](../operations/14-inventar.md#cr-transvoid-021) | DENIED | PARTIALLY_COVERED | Ruxsatli actor bo‘lsa ham key conflict. |
| A → B → A | P1 → A1 → P1 | P1 | [CR-STOCKEDIT-014](../operations/14-inventar.md#cr-stockedit-014) | DENIED | PARTIALLY_COVERED | Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. |
| A → B → C | P1 → R1 → P2 | P2 | [CR-STOCKEDIT-015](../operations/14-inventar.md#cr-stockedit-015) | DENIED | PARTIALLY_COVERED | Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. |
| A → B → C | T1 → A1 → P1 | P1 | [CR-STOCKEDIT-016](../operations/14-inventar.md#cr-stockedit-016) | DENIED | PARTIALLY_COVERED | Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. |

## Qarorlar

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → C | P1 → A1 → A2 | A2 | [CR-MIX-007](../operations/15-qarorlar.md#cr-mix-007) | CONDITIONAL | PARTIALLY_COVERED | Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. |
| A → B → A | A1 → P1 → A1 | A1 | [CR-MIX-008](../operations/15-qarorlar.md#cr-mix-008) | CONDITIONAL | PARTIALLY_COVERED | Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. |
| A → B → C | T1 → A1 → A2 | A2 | [CR-MIX-009](../operations/15-qarorlar.md#cr-mix-009) | CONDITIONAL | PARTIALLY_COVERED | Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-METRIC-011](../operations/15-qarorlar.md#cr-metric-011) | CONDITIONAL | NOT_COVERED | Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. |
| A → B → A | R1 → A1 → R1 | R1 | [CR-METRIC-012](../operations/15-qarorlar.md#cr-metric-012) | CONDITIONAL | NOT_COVERED | Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. |

## Jonli navbat

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → G1 → A1 | A1 | [CR-LIVE-029](../operations/16-jonli-navbat.md#cr-live-029) | DENIED | NOT_COVERED | Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. |
| A → B → A | A1 → R1 → A1 | A1 | [CR-LIVE-030](../operations/16-jonli-navbat.md#cr-live-030) | DENIED | NOT_COVERED | Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. |
| A → B → A | A1 → D1 → A1 | A1 | [CR-LIVE-031](../operations/16-jonli-navbat.md#cr-live-031) | DENIED | NOT_COVERED | Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. |
| A → B → A | P1 → D1 → P1 | P1 | [CR-LIVE-032](../operations/16-jonli-navbat.md#cr-live-032) | DENIED | NOT_COVERED | Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. |

## Oquv

| Shakl | Yo‘l | Amal ijrochisi | ID | Kod | Qamrov | Holat yoki sabab |
|---|---|---|---|---|---|---|
| A → B → A | A1 → A2 → A1 | A1 | [CR-TRRUN-004](../operations/17-oquv.md#cr-trrun-004) | CONDITIONAL | NOT_COVERED | Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. |
| A → B → C | A1 → A2 → A3 | A3 | [CR-TRRUN-005](../operations/17-oquv.md#cr-trrun-005) | CONDITIONAL | NOT_COVERED | Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. |
| A → B → A | A1 → D1 → A1 | D1 | [CR-TRRUN-012](../operations/17-oquv.md#cr-trrun-012) | CONDITIONAL | PARTIALLY_COVERED | Faqat mini_training queue va eventlar. Yangi ko‘rinishdan oldin eski controls bilan ishlash xavfli. |
