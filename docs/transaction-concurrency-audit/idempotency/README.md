# 7. Takror uzatish

[232 qator](../idempotency-matrix.csv) · [kalit izlari](keys.csv) · [qoidalar va satrlar](../models/replay.psv) · [aniq tartiblar](../timelines/README.md).

| Sinf | Soni | Birinchi effekt commit bo‘lgach ayni actor va ayni yaroqli tana tezda takrorlansa |
|---|---:|---|
| IDEMPOTENT | 62 | Saqlangan natija, kalit yoki maqsad holati asosiy effektni takrorlatmaydi. Javob dastlabki nusxa yoki joriy holat bo‘lishi mumkin |
| DUPLICATE_REJECTED | 73 | Muvaffaqiyatli o‘tishdan keyin eski holat, revision, nom yoki unique sharti to‘sadi. Bu javobni tiklash kafolati emas |
| CONDITIONALLY_IDEMPOTENT | 80 | Ixtiyoriy kalit, oqim turi, oraliq yozuv, tekshirilmagan farq, yon ta’sir yoki o‘zgarmagan to‘plamga bog‘liq |
| NON_IDEMPOTENT | 17 | Shu tanadan yana effekt olish mumkin bo‘lgan kamida bitta yaroqli yo‘l bor |
| UNKNOWN | 0 | Asosiy effekt bo‘yicha ajratilmagan amal qolmadi. Mijoz, deploy va ayrim yon ta’sirlar ochiq |

Chegara — autentifikatsiya, vakolat va obyekt avvalgi requestga mos. Natija ma’lum bo‘lib, orada holat o‘zgarganida hatto set-to-value yozuvi ham eski qarorni qaytarishi mumkin. Ataylab yana bir xil ish qilish alohida niyat. 17 ta aniq takrorlanuvchi amal bilan 80 shartli amalni bitta nuqson soniga qo‘shmadik. Xatolik mustaqil [topilmada](../findings/README.md) asoslanadi.

## Ustunlar

- `business_key` mijoz va server kimni yoki nimani teng deb bilishini ko‘rsatadi. `ui_token_candidates` va `server_token_candidates` lexical yo‘nalish. Masalan, sessiya tokeni, state revision yoki server yasagan event har doim ham client idempotency key vazifasini bajarmaydi. `keys.csv` dagi manzillarni `source` bilan birga o‘qing.
- `exact_after_commit` o‘zgarmas tana va javob, `same_intent_new_id` yangi ID bilan o‘sha ish, `same_key_other_payload` o‘sha kalitdagi farq. `while_first_pending` birinchi so‘rov tugamaganida ishlaydigan nazorat. `after_known_rollback` faqat rollback tasdiqlansa. Commit ACK uzilsa [recovery](../recovery/README.md) kerak.
- `duplicate_effect`, `remaining_side_effect` va `confirm_success` ni alohida solishtiring. Faqat HTTP status yoki DB satri soni bilan cheklanmang. `sql_ids` kalitga aloqador nomzodlar, to‘liq majmua [SQL aloqalari](../operations/operation-sql.csv), [himoyalar](../locking/protection.csv), [DDL](../postgresql/ddl.csv) va [test xaritasi](../test-coverage.csv) orqali operation_id bilan topiladi.
- Start va Finishda server event qayta yaratilishi mumkin, odatiy ikkinchi o‘tishni current state to‘sadi. Cancel Start, Reopen, Reclose, Re-pause va Temporary Pause amallarida birinchi natija receipt bilan tanilishi mumkin. Eski receipt javobi bugungi sessiya holatini kafolatlamaydi.
- Rulonni bo‘lish va tayyorlovdagi sarfni saqlangan kalitda qayta tekshirish mumkin. Yangi stock qabuliga yangi kalit berish yana kirim keltirishi mumkin. `owner_ref + order_id` bo‘yicha sarf cheklovi barcha egalar uchun yagona sarf qoidasi emas.
- `RACE-MOLD-DELTA-001` da 3 donadan bittasi o‘tkazilib, javob yo‘qoladi. Bir xil tanani yana yuborish manbada 1, nishonda 2 qoldiradi. Jami 3 saqlanganiga qaramay operator faqat 1 dona ko‘chirgan. Qabul, harakat va foydalanishga berish alohida effektlar.
- `RACE-PAINT-001` da ikkala javob ham 200 bo‘lishi mumkin, saqlangan miqdor bitta. Ikkinchi so‘rov boshqa hisobni olib, o‘z qoralamasini o‘chiradi. `RACE-EPC-001` da esa ketma-ket replay bilan ikkala lookup avval kelgan holat farq qiladi.

Runtime yoki fizik printer sinovi yo‘q. Sinflar serverga aynan ko‘rsatilgan tana kelishiga shartlangan. Mobil ilova yopilib ochilgach o‘sha kalit saqlanishi alohida [V2 savoli](../mobile-concurrency/README.md).
