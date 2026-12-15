# Ish sessiyasi

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-START-001 · Ikki operator bir ishni boshlaydi

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-START-001

A `OP-START-001` · B `OP-START-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Bir apparat M, order O pending, queue row yo‘q, ikkala operator vakolatli. Oddiy boshlash, bir xil snapshot
**Sinxronlash.** Ikkala prepare tugagach Bni order advisory oldida ushla

1. A va B M,O ni pending deb rejalaydi
2. A BEGIN, order va M advisory, target FOR UPDATE topilmaydi
3. A queue insert in_progress, active session va event yozadi
4. B BEGIN, shu order uchun kutadi
5. A COMMIT
6. B targetni qayta o‘qiydi, pending mos emas va rollback

- A — Bitta Start OK. B — QueueActionNotAllowed yoki tayyorlashda rad.
- **Kutiladi.** O uchun bir active, bir Start, boshqa bandlik yo‘q
- **Kod yo‘lida.** A saqlanadi. Bo‘sh satrni advisory va keyingi from_state tekshiruvi qoplaydi
- **Nazorat.** A rollback qilsa Bga ruxsat, boshqa apparat mustaqil

`E:src/core/production_map/queue/execution.rs:27-49,283-298` · `E:src/db/postgres_production_map/queue/helpers.rs:100-141,370-391` · `E:migrations/postgres/0066_canonical_authority_remainder.sql:771-774`

INV-QUEUE-001, INV-SESSION-001 · PAIR-10C393C2E

## RACE-PEER-001 · Turli ishlar bitta apparatga da’vo qiladi

**PROTECTED** · WRITE_SKEW · P1 · HIGH · PG2 · GAP-PEER-001

A `OP-START-001` · B `OP-START-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Ikki mustaqil AppState, FreePick va ikki slot, M bo‘sh, O1 va O2 pending. Oddiy R192
**Sinxronlash.** Ikkala prepare bir xil states oldi, B M guardida kutadi

1. A O1 va M qulfi bilan snapshotni tasdiqlaydi
2. B O2ni oladi va Mda kutadi
3. A O1 in_progress va sessionni commit qiladi
4. B o‘z O2 holati mosligini ko‘radi
5. B barcha queue state FOR UPDATE va policy FOR SHARE oladi
6. queue_expected_states O1ni aks ettirmaydi, B abort

- A — OK. B — QueueActionNotAllowed.
- **Kutiladi.** Eski qaror bilan ikkinchi ish yo‘q
- **Kod yo‘lida.** B sig‘im yetarli bo‘lsa ham snapshot solishtirishidan o‘tmaydi. Shu holat uchun universal bitta slot taxmin qilinmadi
- **Nazorat.** Bitta slot, strict queue, bir AppState va birinchi rollback

`E:src/core/production_map/queue/actions.rs:7-52` · `E:src/core/production_map/queue/execution.rs:283-298` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:135-143` · `E:src/db/postgres_production_map/temporary_pause.rs:89-137` · `E:src/db/postgres_production_map/capacity/helpers.rs:456-490`

INV-OCCUPANCY-001, INV-QUEUE-001 · PAIR-10C393C2E

## RACE-TAP-START-001 · Bir operator Startni ikki marta bosadi

**PROTECTED** · DUPLICATE_CREATION · P2 · HIGH · PG · GAP-TAP-START-001

A `OP-START-001` · B `OP-START-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Bitta AppState, ayni telefon yoki ikki token, pending O, boshqa o‘tish yo‘q
**Sinxronlash.** Bni apparatus scoped guard metodida kutdirish

1. A guard olib assignmentni o‘qiydi
2. B request yetadi, Mda kutadi
3. A event va active ishni commit qiladi
4. Guard bo‘shagach B yangidan prepare qiladi
5. in_progress dan Start yo‘q

- A — OK. B — Rad, oldingi muvaffaqiyat javobi avtomatik qaytmaydi.
- **Kutiladi.** Bitta session va bir Start tarixi
- **Kod yo‘lida.** Takror saqlanmaydi, lekin foydalanuvchi xato ko‘rishi mumkin
- **Nazorat.** Start → Cancel → eski Start alohida sinov

`E:src/http/handlers/admin/production_maps/queue_actions.rs:155-176` · `E:src/core/production_map/service_parts/resolve_canonical_apparatus.rs:125-168` · `E:src/core/production_map/queue/state.rs:117-153` · `E:src/core/production_map/progress_session/ids.rs:6-21`

INV-SESSION-001, INV-HISTORY-001 · PAIR-10C393C2E

## RACE-START-CANCEL-001 · Start va Cancel Start ketma-ket keladi

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG · GAP-START-CANCEL-001

A `OP-START-001` · B `OP-CANCEL-001`. Aparatchi, Rezka masteri, Brigader doirasida | Aparatchi, Rezka masteri.

**Boshlanish.** O pending, S0 avval bekor qilingan, yangi Start S1. B faqat eski session va tokenni biladi
**Sinxronlash.** A asosiy commitdan so‘ng, javobidan oldin eski Bni yuborish

1. A S1 checkpoint va eventni bitta TXda yozadi
2. B eski token bilan order va apparatni kutadi
3. A commitdan keyin B cancel-start:S0 tokeni receiptini o‘qiydi
4. Mos bo‘lsa erta Ok, nomos bo‘lsa rad
5. S1ga DELETE yo‘q

- A — OK. B — Avvalgi bekor uchun Ok yoki rad.
- **Kutiladi.** S1 davom etadi
- **Kod yo‘lida.** S1ning haqiqiy tokeni commitdan oldin odatiy mijozga ko‘rinmaydi. Yangi yaroqli Cancel keyin kelib ishlatilmagan S1ni bekor qilishi mumkin
- **Nazorat.** S1ning haqiqiy tokeni, noto‘g‘ri actor, S1da yangi chiqim

`E:src/db/postgres_production_map/cancel_start.rs:174-268,286-340` · `E:src/http/handlers/admin/production_maps/cancel_start.rs:11-35`

INV-QUEUE-001, INV-SESSION-001 · PAIR-40DDA27C9

## RACE-PAUSE-FINISH-001 · Pause bilan oddiy Finish raqobati

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-PAUSE-FINISH-001

A `OP-PAUSE-001` · B `OP-FINISH-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** O in_progress, ikkala amal shu S uchun ruxsatli, Bosma complete_without_output emas
**Sinxronlash.** Ikkala yozuv in_progress dan tayyor bo‘lgach A oldin

1. A va B o‘z planini tayyorlaydi
2. A order va apparat, queue FOR UPDATE oladi
3. B advisoryda kutadi
4. A paused holati, session va tegishli chiqimni commit qiladi
5. B from_state tekshiruvda pausedni ko‘rib qaytadi

- A — OK. B — Noto‘g‘ri transition.
- **Kutiladi.** Faqat Aning chiqimi va paused ish
- **Kod yo‘lida.** Teskari tartibda yakun saqlanadi va Pause eski bo‘ladi
- **Nazorat.** Detached Bosma uchun aniq closing batch va expected payload

`E:src/core/production_map/queue/state.rs:125-153` · `E:src/core/production_map/queue/execution.rs:164-182` · `E:src/db/postgres_production_map/queue/helpers.rs:100-121` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:135-168`

INV-SESSION-001, INV-QUEUE-001 · PAIR-3443B03C3

## RACE-RESUME-001 · Ikki Resume bir pauzadan

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-RESUME-001

A `OP-RESUME-001` · B `OP-RESUME-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** O paused, mos ishchi va resurslar, bir xil checkpoint
**Sinxronlash.** A qulfni olgach B ham da’vo qiladi

1. A va B pausedni ko‘radi
2. A order, M va joriy sessionni tekshiradi
3. B shu orderda kutadi
4. A in_progress va resume progressni commit qiladi
5. B from_state yoki eski session witnessda abort

- A — OK. B — Rad.
- **Kutiladi.** Bir marta davom etish
- **Kod yo‘lida.** Qo‘shimcha resume event saqlanmaydi
- **Nazorat.** Requeued pending va vaqtincha pauza uchun alohida

`E:src/core/production_map/queue/state.rs:137-153` · `E:src/db/postgres_production_map/re_pause.rs:20-50` · `E:src/db/postgres_production_map/temporary_pause.rs:89-139` · `E:src/db/postgres_production_map/queue/helpers.rs:100-121`

INV-QUEUE-001, INV-SESSION-001 · PAIR-68B562E24

## RACE-RESUME-FINISH-001 · Resume va Finish chegarasi

**PROTECTED** · CHECK_THEN_ACT · P1 · HIGH · PG2 · GAP-RESUME-FINISH-001

A `OP-RESUME-001` · B `OP-FINISH-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** paused, aslida roll_detached Bosma, oldingi chiqim tasdiqlangan. B maxsus complete_without_output va ayni output id bilan, A haqiqiy davom ettirish bilan
**Sinxronlash.** Ikkala tegishli preflight o‘tsa A ni oldin qo‘yish

1. Oddiy Complete paused dan darhol rad. Maxsus yopish batch va payloadni oladi
2. A lock bilan pausedni in_progressga o‘tkazadi
3. B orderda kutadi
4. A commit
5. B paused anchor yoki roll_detached payload mosligini yo‘qotadi, rollback

- A — Yaroqli Resume OK. B — Stale close rad yoki oldinroq validation rad.
- **Kutiladi.** Continuation qoladi, eski close uni bosmaydi
- **Kod yo‘lida.** Qayta tayyorlangan oddiy Finish keyingi yangi amal bo‘lishi mumkin
- **Nazorat.** Teskari tartib, eski batch id, oddiy paused

`E:src/core/production_map/queue/execution.rs:164-184,225-259,301-316` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:145-157`

INV-QUEUE-001, INV-SESSION-001 · PAIR-3C2383B6A

## RACE-RESUME-CANCEL-001 · Resume va avvalgi Startni bekor qilish

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG · GAP-RESUME-CANCEL-001

A `OP-RESUME-001` · B `OP-CANCEL-001`. Aparatchi, Rezka masteri, Brigader doirasida | Aparatchi, Rezka masteri.

**Boshlanish.** Oldingi Startdan keyin Pause bor. B eski Cancel tokenida. Cancel va Resume bir holatda ikkisi yaroqli deb olinmaydi
**Sinxronlash.** A commitidan keyin B eski token bilan lock oladi

1. A pausedni ochadi va yangi progress yozadi
2. B aniq session va tokenni o‘qiydi
3. Oxirgi voqea Start emas yoki checkpoint yo‘q
4. B tiklashdan oldin rad, DML qolmaydi

- A — OK. B — Rad yoki allaqachon tasdiqlangan eski receipt.
- **Kutiladi.** Ish faol va keyingi tarix qoladi
- **Kod yo‘lida.** Faqat in_progress ga qaytish Cancelga yetarli emas
- **Nazorat.** Resume oldidan Cancel va boshqa actor

`E:src/db/postgres_production_map/cancel_start.rs:214-289` · `E:src/core/production_map/queue/state.rs:136-153`

INV-QUEUE-001, INV-SESSION-001, INV-PROGRESS-001 · PAIR-3A1069BD2

## RACE-FINISH-001 · Bir sessionni ikki marta yakunlash

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-FINISH-001

A `OP-FINISH-001` · B `OP-FINISH-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** O faol, yakuniy oddiy complete, correction, stage reentry va partial output yo‘q. Metrika yaroqli
**Sinxronlash.** A queue yozganida B order advisoryni so‘raydi

1. Ikkalasi in_progress, bir session va bir inputni ko‘radi
2. A order va M lock, map fingerprint, from_state, stock tekshiradi
3. B orderda kutadi
4. A completed va yagona output, history, WIP, sarfni commit qiladi
5. B completedni ko‘rib rollback, yangi event id yordam bermaydi

- A — OK yoki commitdan keyingi status xatosi. B — Ikkinchi transition rad.
- **Kutiladi.** Bitta yakun va tegishli chiqimlar to‘plami
- **Kod yo‘lida.** Ikki terminal yozuv uchun yo‘l yopiq. Yangi sikldagi eski retry bundan mustasno
- **Nazorat.** Birinchi rollback, yangi sikl va partial yakun

`E:src/core/production_map/queue/state.rs:145-153` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:79-143,282-379` · `E:src/db/postgres_production_map/queue/helpers.rs:106-121`

INV-QUEUE-001, INV-SESSION-001, INV-OUTPUT-001, INV-HISTORY-001 · PAIR-79B0F0460

## RACE-FINISH-REOPEN-001 · Finish ortidan darhol Reopen

**PROTECTED** · STALE_READ · P1 · HIGH · PG · GAP-FINISH-REOPEN-001

A `OP-FINISH-001` · B `OP-REOPEN-001`. Aparatchi, Rezka masteri, Brigader doirasida | Aparatchi, Rezka masteri.

**Boshlanish.** A hali yakunlamagan S, Bda eski preview yoki hali nishon yo‘q
**Sinxronlash.** Ikki nuqta, A commitidan oldin va keyin preview

1. A yakun TXda turadi
2. B eski ko‘rinishda preview qiladi yoki lockda kutadi
3. A COMMIT va yakun dalili paydo bo‘ladi
4. B yangi preview olsa execute qayta prepare va to‘liq targetni solishtiradi
5. Mos kelsa continuation paused va teskari hodisa bir TXda

- A — OK. B — Stale yoki yaroqsiz rad, aniq yangi target bo‘lsa OK.
- **Kutiladi.** Faqat joriy, ruxsatli yakun qayta ochiladi
- **Kod yo‘lida.** Eski preview keyingi ishning avtomatik huquqi emas
- **Nazorat.** Orada WIPni boshqa stage olishi, boshqa actor

`E:src/db/postgres_production_map/reactivation_parts/preview.rs:1-24,49-110,291-361` · `E:src/db/postgres_production_map/reactivation_parts/prepare.rs:14-55`

INV-QUEUE-001, INV-SESSION-001, INV-PROGRESS-001 · PAIR-08052F7D3

## RACE-REOPEN-001 · Ikki bir xil Reopen

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-REOPEN-001

A `OP-REOPEN-001` · B `OP-REOPEN-001`. Aparatchi, Rezka masteri.

**Boshlanish.** Yopilgan, qayta ochilishi mumkin S, downstream yo‘q. Bda A bilan bir token, target va actor
**Sinxronlash.** Bni execute oldida, A receipt INSERTdan keyin ushlash

1. Ikkalasi preview qilishi mumkin
2. A order va M lock bilan reactivation:token yo‘qligini ko‘radi
3. B order kutadi
4. A continuation, zarur reversal, eventni commit qiladi
5. B receiptni solishtiradi va qayta ishlamay Ok

- A — OK. B — Mos bo‘lsa replay OK.
- **Kutiladi.** Bitta continuation, bir reversaldan ortiq emas
- **Kod yo‘lida.** Receipt actor, stage, source session va batchni ham tekshiradi
- **Nazorat.** A bilan bir token, boshqa actor yoki batch rad

`E:src/db/postgres_production_map/reactivation_parts/preview.rs:27-101,340-361` · `E:migrations/postgres/0144_raw_material_consumption_reversal.sql:30`

INV-SESSION-001, INV-QUEUE-001, INV-MATERIAL-001 · PAIR-3CC6FB252

## RACE-RECLOSE-001 · Bir continuationni ikki marta qayta yopish

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-RECLOSE-001

A `OP-RECLOSE-001` · B `OP-RECLOSE-001`. Aparatchi, Rezka masteri.

**Boshlanish.** Reopen qilingan paused S2, keyingi real ish yo‘q. Bir actor, token va session
**Sinxronlash.** A lock olganidan keyin B execute

1. A oxirgi reactivation, mapa, status va worked shartini tekshiradi
2. B order kutadi
3. A asl yakunni qaytaradi va reactivation-reclose:token commit qiladi
4. B receipt scope mos, yangi session yoki stockni o‘zgartirmaydi

- A — OK. B — Replay OK.
- **Kutiladi.** Bir tiklash, qo‘shimcha production miqdori yo‘q
- **Kod yo‘lida.** Saqlangan layer remainder maxsus istisno. Eski physical receipt bekor qilinmaydi
- **Nazorat.** Orada yangi Resume yoki output bo‘lsa rad

`E:src/db/postgres_production_map/reactivation/reclose.rs:13-128,177-218`

INV-SESSION-001, INV-QUEUE-001 · PAIR-0EC68D0B1

## RACE-TEMP-001 · Vaqtincha pauza va bir vaqtning o‘zida yakun

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-TEMP-001

A `OP-TEMP-PAUSE-001` · B `OP-FINISH-001`. Aparatchi, Rezka masteri | Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Operatorga tegishli real active S, vaqtincha pauza tokeni joriy, B oddiy complete tayyorlagan
**Sinxronlash.** A tokenni tasdiqlaganidan so‘ng Bni orderda kutdirish

1. A order va apparatni oladi, receipt yo‘q
2. A states va policy, sessiondan yangidan hisoblangan hashni tekshiradi
3. A suspension bilan commit qiladi
4. B oldingi in_progress uchun state tekshiruvidan o‘tmaydi

- A — OK. B — Rad.
- **Kutiladi.** Qoldiq va held kirimlar ikki marta ishlanmaydi
- **Kod yo‘lida.** Teskari yo‘lda completed S uchun control yo‘q. Token replay faqat scope mos bo‘lsa
- **Nazorat.** Yangi token, o‘zgargan policy, begona actor, eski session

`E:src/core/production_map/temporary_pause.rs:18-41,150-183` · `E:src/db/postgres_production_map/temporary_pause.rs:31-89,139-211` · `E:src/db/postgres_production_map/queue/helpers.rs:100-141`

INV-SESSION-001, INV-QUEUE-001 · PAIR-1393A3CED

## RACE-REPAUSE-001 · Re-pause va Rezka chiqimi

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-REPAUSE-001

A `OP-OUTPUT-001` · B `OP-REPAUSE-001`. Aparatchi, Rezka masteri, Brigader doirasida | Aparatchi, Rezka masteri.

**Boshlanish.** Ish R resume qilindi, operator avvalgi pauzaga qaytarmoqchi. R bekor receipt yo‘q
**Sinxronlash.** Bni latest eventdan oldin, A orderni birinchi oladi

1. A recorded frame, event va sessionni saqlaydi
2. A commitdan so‘ng B order va apparatni oladi
3. State hali in_progress bo‘lsa ham latest event ID R emas
4. B tiklamaydi

- A — OK. B — QueueActionNotAllowed.
- **Kutiladi.** A kadri va amaldagi session saqlansin
- **Kod yo‘lida.** State mosligiga qo‘shimcha oxirgi event va checkpoint talab qilinadi
- **Nazorat.** Ikki bir xil R, boshqa operator, keyingi material, yangi Resume

`E:src/db/postgres_production_map/re_pause.rs:53-138` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:157-181,246-319` · `E:migrations/postgres/0146_resume_pause_checkpoint.sql:1-55`

INV-SESSION-001, INV-REPORT-001, INV-QUEUE-001 · PAIR-571075FFD
