# 03 · Vaqtincha yechish va qaytish

[Asosiy qoida](../../temporary-order-pause.md) bo‘yicha biriktirilgan ijrochi ishni yecha oladi. Jismoniy rulon, kadrlar, ishning boshlanish vaqti va sarf saqlanadi. Kvitansiya stopni bajargan shaxsga bog‘liq. [Q1](../../cross-role-matrix/open-questions/README.md#q1) boshqa xodim qaytganda mehnat va chiqindi kimga yozilishi haqida. Bu savol ochiq. Keyingi muallif haqida test orqali qaror qabul qilinmadi.

| ID | Mustaqil kutilgan natija |
|---|---|
| CR-TEMP-003…007 | Bosma 100 m kirimi va 46 m lik birinchi Cut kadri saqlanadi. Navbat va band vaqt paused. Xodim va rol sessiyada o‘zgarmaydi. Stop tarixidagi shaxs so‘rovni yuborgan ijrochi. Yangi kadr yoki QR yo‘q. |
| CR-TEMP-010…015 | Bir xodim, apparat va buyurtmaning ikki alohida Start natijasi. Oldingi ID, oldingi token, ikkalasi va o‘lchovdan avvalgi token alohida rad. Nazorat yaroqli qoladi. |
| CR-TEMP-016…019 | A → A2 → A, A → R → A, R → A → R va R → R2 → R. Dastlabki egaga boshqa shaxsning kvitansiyasi rad. To‘xtatganning ayni so‘rovi keyingi ishni orqaga qaytarmaydi. |
| CR-TEMP-020…026 | Frozen ishda stop nazorati yo‘q. Operator bo‘lmagan admin ham joriy valid token bilan stop qila olmaydi. |
| CR-TEMPRESUME-019…024 | Ikkinchi, haqiqiy bo‘sh input bilan batch, QR yoki ikkalasi berilsa `ProgressBatchNotResumable`. |
| CR-TEMPRESUME-025…030 | Bandlik boshqa sessiyaga o‘tganda `ProgressBatchInUse`. Asl rezerv tiklangach kirimni almashtirmasdan davom etish mumkin. |
| CR-TEMPRESUME-031…036 | O‘lchovli pauzadan keyingi haqiqiy checkpoint vaqtincha yechilganda yo‘qoladi. Davom etilgandan so‘ng ham huquq tiklanmaydi, eski Re-pause rad. |

[Cut testi](../../../tests/temporary_pause/cut_handoff.rs) avvalgi sinovning o‘zgarishsiz saqlangan tayyorlovini ishlatadi. Dastlab o‘zgargan rezerv uchun umumiy `ProgressBatchNotResumable` kutilgan edi. [Qaytish yo‘li](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_opening_lamination_input.rs) boshqa sessiya bandligini saqlangan rezervning keyingi tekshiruvidan avval aniqlaydi. Shu holatga aniq `ProgressBatchInUse` va uskuna nomi kiritildi. Qolgan radlar va oldin-keyin taqqoslashlar saqlandi.

[Checkpoint testi](../../../src/core/production_map/tests/cross_role/temporary.rs) keyingi ishning mehnat hisobini baholamaydi. [SQL sinovi](../../../tests/resume_re_pause/cross_role.rs) ikkala pauza turidan foydalangani uchun `resume_re_pause` to‘plamida va `RE_PAUSE_TEST_DATABASE_URL` bilan bajariladi. Unda avvalgi tarixning barcha satrlari, yangi nol miqdor, QR bo‘shligi, kvitansiya va uning muallifi tekshiriladi. Kompilyatsiya ijobiy, PostgreSQL ijrosi yo‘q. Mobil menyu testlari haqiqiy serverni chaqirmaydi.
