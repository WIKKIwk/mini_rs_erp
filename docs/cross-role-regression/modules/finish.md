# 04 · Tugatish, qayta ochish va qayta yopish

Taqqoslashda REOPEN uchun 7 ta, RECLOSE uchun 15 ta, nol o‘lchovli APPROVE uchun 8 ta ID bor. FINISH ning boshqa shartlari tarixiy qatlamda qoladi. [Muddatidan avval tugatish](../../premature-completion-reactivation.md) bo‘yicha Reopen ishni boshqa xodim uchun ham ochishi mumkin. Reclose birinchi Resumegacha qayta ochgan xodimga beriladi.

## Qabul mezonlari

| ID | Amal va o‘zgarmas natija |
|---|---|
| CR-REOPEN-005, 006 | R1 tugatgan liniyada A1 yoki R2 aynan o‘z previewidan foydalanadi. Yangi paused davom xodimi o‘zgaradi. Avvalgi Complete, ishlab chiqaruvchi, bosqich va QR saqlanadi. Bitta ish ikki marta hisoblanmaydi. |
| CR-REOPEN-007…010 | A → A2, A → R, R → A va R → R2. Boshqa shaxsning previewi bilan Reopen mumkin emas. O‘z previewi bilan yonma-yon ijobiy nazorat. |
| CR-REOPEN-013 | Lam chiqishi keyingi xodim tomonidan Cutga olingan. Davom etish kirimi bo‘sh bo‘lsa Lam qayta ochilishi mumkin. Keyingi ijrochining sessiyasi va WIP ma’lumotlari aynan saqlanadi. |
| CR-RECLOSE-004…006 | Boshqa xodim va boshqa rolga bir xil sessiya, bosqich va haqiqiy token bilan qayta yopish rad. Bir xil ref boshqa rol bilan ham sinaladi. |
| CR-RECLOSE-009…020 | Reopen → Resume → Re-pause. Birinchi xodim qaytsa ham, uchinchi odam kelsa ham, joriy ijrochi urinib ko‘rsa ham, asl Reclose qaytmaydi. |
| CR-APPROVE-015…022 | A yoki R da izohli nol chiqindi. Admin yoki brigader qarori pending so‘rovni yopadi. Keyingi rahbarning rad javobi birinchi qarorni va yopilgan ishni o‘zgartirmaydi. |

## Mustaqil dalil va qatlamlar

[Oldingi tasdiq](../../../src/http/admin_route_tests/completion_requests.rs) va [oldingi rad](../../../src/http/admin_route_tests/completion_rejections.rs) xodimga yuboriladigan qaror va navbatning bir-biriga mos ikki yakunini belgilaydi. Ularning yagona pending yozuvi [bazadagi shart](../../../migrations/postgres/0062_concurrency_idempotency_constraints.sql) bilan ham cheklangan. Yangi talabda ikkala profil oldin ko‘rgan aynan bitta so‘rov haqida gap ketadi. Yangi ariza berish bo‘yicha qoida chiqarilmaydi.

[PostgreSQL sinovida](../../../tests/work_reactivation/cross_role.rs) birinchi qaror ham qayta ochilgan ishda bajariladi. Oldingi Complete, o‘zgarmas hisobot, rezerv, yozuvlar soni, nol progress va rad etilganda barcha tegishli SQL satrlari solishtiriladi. Mavjud fixturega ajratilgan pool parametri beriladi. Sinovlar har biriga alohida vaqtinchalik baza ochadi, `REACTIVATION_TEST_DATABASE_URL` kerak. Ular bazaning test egasi orqali ishlaydi. Ishchi login ruxsati yoki jonli muhitga moslik bu testlar bilan isbotlanmaydi. To‘rtta sinov kompilyatsiya va ro‘yxatdan o‘tdi. SQL ijrosi tasdiqlanmagan.

[V2 API testlari](../../../../accord_mobile_v2/test/cross_role/completion_test.dart) server javobi o‘rnida MockClient ishlatadi. Reopen targeti hisob almashganda qolib ketmasligi va qayta o‘qilgan Reclose ruxsatida ham shaxs tekshirilishi kutiladi. Birinchi va ikkinchi qarorda boshqa bearer hamda bitta ariza ID ishlatiladi.


## Rust sinovlari

- [CR-APPROVE-015…022](../../../src/http/admin_route_tests/queue_progress/cross_role/completion.rs). Haqiqiy HTTP marshrutiga xotira orqali nol chiqindi bo‘yicha so‘rov yuborildi. Birinchi tasdiqdan keyin ikkinchi rahbarning rad qarori 400 va `queue_action_not_allowed` bilan qaytdi. Ijrochilar, avvalgi qaror, tarix, sessiya va ishlab chiqarish natijalari o‘zgarmadi. Ikki so‘rov ketma-ket bajarildi.
- [CR-RECLOSE-009…012](../../../src/core/production_map/tests/cross_role/finish.rs). Birinchi urinish boshqa xodimning darhol Resume qilishi sabab `ProgressBatchNotResumable` bilan to‘xtadi. [Resume sharti](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_opening_lamination_input.rs#L295) bo‘yicha bu yangi davomda hali o‘z chiqimi yo‘q. To‘rtta juftlikda rad etilganda holat va avvalgi huquq saqlanishi tekshirildi. Egasi Resume qilganda eski Reclose tugadi. O‘lchovli pauzadan so‘ng boshqa xodim ishni davom ettirdi va qayta to‘xtatdi. Reclose tiklanmadi, oldingi WIP va yangi chiqim saqlandi.
- Birinchi Resume darhol `_reactivation_started`ni yozishi tekshirildi. O‘lchovli pauzadan keyin ushbu ichki belgining saqlanishini xotira omborida kutgan tekshiruv `null` oldi. Keyingi yozuvlarda belgini [PostgreSQL](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L378) saqlaydi. Xotirada yakuniy holat, xodim, Reclose huquqi va partiyalar tekshirildi. Eski token bilan SQL so‘rovi hali bajarilmagan. Shuning uchun to‘rtta holat `LAYER_ONLY`.
