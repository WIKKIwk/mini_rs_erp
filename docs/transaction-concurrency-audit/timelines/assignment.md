# Xodim va uskuna

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-ASSIGN-WORKER-001 · Ikki Rezka masteri bitta ishchini tahrirlaydi

**PROTECTED** · LOST_UPDATE · P1 · HIGH · RUST · GAP-ASSIGN-WORKER-001

A `OP-REZKA-ASSIGN-001` · B `OP-REZKA-ASSIGN-001`. Admin, Brigader yoki Rezka masteri doirasida.

**Boshlanish.** Bitta AppState, bir worker W, current_cut={M}, ikki master ham shu eski to‘plamni yuboradi. Ochiq active yo‘q
**Sinxronlash.** A guardga kirgan, B ham shu guardni so‘ragan

1. A previous ni joriy to‘plamga solishtiradi
2. A W uchun M1ga o‘zgartiradi va JSON save muvaffaqiyatli
3. A guardni qo‘yib yuboradi
4. B current_cutni qayta o‘qiydi
5. M1≠M, B yozmaydi

- A — OK. B — rezka_assignment_changed.
- **Kutiladi.** W uchun faqat M1, boshqa turdagi apparatlar saqlanadi
- **Kod yo‘lida.** Rezka yo‘li bitta processda eski tahrirni rad etadi
- **Nazorat.** Bo‘sh tanlov, boshqa worker, kutilgan yangi to‘plam

`E:src/http/handlers/admin/rezka_master.rs:225-310` · `E:src/store/role_store.rs:66-76`

INV-ASSIGN-001 · PAIR-9C4DC80C7

## RACE-ASSIGN-MACHINE-001 · Ikki master bir apparatni turli operatorga beradi

**BUSINESS_DECISION_REQUIRED** · WRITE_SKEW · P2 · HIGH · RUST · GAP-ASSIGN-MACHINE-001

A `OP-REZKA-ASSIGN-001` · B `OP-REZKA-ASSIGN-001`. Admin, Brigader yoki Rezka masteri doirasida.

**Boshlanish.** A va B boshqa worker, bitta yangi M, ikki oldingi scope to‘g‘ri, ikkalasi ham Rezka doirasida
**Sinxronlash.** A save tugaydi, B o‘z workerini qayta o‘qiydi

1. A W1 keyni yozadi
2. B guard oladi va W2ning oldingi M2sini tekshiradi
3. W1ning Mni egallaganligi W2 keyiga conflict bermaydi
4. B W2 keyini saqlaydi

- A — OK. B — Ko‘p assignment mumkin bo‘lsa OK.
- **Kutiladi.** UNKNOWN. Bitta apparatda bir yoki bir necha ruxsatli ishchimi
- **Kod yo‘lida.** Ikkala worker ham Mni ko‘rishi mumkin, bu ikki active session degani emas
- **Nazorat.** Smena almashuvi, bir xil W va M, active ishni olib tashlash

`E:src/core/authz/normalize.rs:64-106` · `E:src/http/handlers/admin/rezka_master.rs:249-305` · `E:src/store/role_store.rs:66-76`

INV-ASSIGN-001 · PAIR-9C4DC80C7

## RACE-ASSIGN-START-001 · Assignment o‘zgarayotganda Start

**PROTECTED** · CHECK_THEN_ACT · P1 · HIGH · PG · GAP-ASSIGN-START-001

A `OP-REZKA-ASSIGN-001` · B `OP-START-001`. Admin, Brigader yoki Rezka masteri doirasida | Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Bir process, W Mdan chiqariladi, Mda hozir ish yo‘q va Wning boshqa kirish huquqi yo‘q
**Sinxronlash.** Bning birinchi assigned o‘qishi va queue_progress_action_guard oralig‘ida A

1. B Mni ko‘radi
2. A eksklyuziv barrier oladi, active yo‘qligini o‘qiydi va W scope saqlanadi
3. B guard oladi, assignmentni qaytadan o‘qiydi
4. B uchun M yo‘q, ordinary Start rejasi rad

- A — OK. B — Apparatga ruxsat yo‘q.
- **Kutiladi.** O pending, yangi session ochilmaydi
- **Kod yo‘lida.** Birinchi holatning o‘zi yakuniy assignment emas. Teskarisida A active ishni ko‘radi
- **Nazorat.** Ikki AppState va eskirgan role cache alohida

`E:src/http/handlers/admin/production_maps/queue_actions.rs:155-176` · `E:src/core/production_map/queue/execution.rs:21-26` · `E:src/http/handlers/admin/rezka_master.rs:274-305`

INV-ASSIGN-001, INV-SESSION-001 · PAIR-DE5ED85EF

## RACE-ASSIGN-ACTIVE-001 · Ishlayotgan apparatni olib tashlash

**PROTECTED** · CHECK_THEN_ACT · P1 · HIGH · PG · GAP-ASSIGN-ACTIVE-001

A `OP-START-001` · B `OP-REZKA-ASSIGN-001`. Aparatchi, Rezka masteri, Brigader doirasida | Admin, Brigader yoki Rezka masteri doirasida.

**Boshlanish.** W uchun bir active Rezka ish. W alias va joriy apparat to‘g‘ri
**Sinxronlash.** Bni A Start commit va scoped guard tugagach kiriting

1. A Sni active saqlaydi
2. B removed=[M] bilan active_order_run_sessions_for_worker so‘raydi
3. SQL running_on_apparatus sharti status=active va Mni tekshiradi
4. Natija bo‘sh emas, rol o‘zgarmaydi

- A — OK. B — rezka_worker_has_open_run.
- **Kutiladi.** Active W uchun M qoladi
- **Kod yo‘lida.** Some filtri ostida paused, frozen, roll_detached kirmaydi. Umumiy PUT alohida yo‘l
- **Nazorat.** Telefon alias va requeued_at_tail, umumiy assignment

`E:src/http/handlers/admin/rezka_master.rs:275-297` · `E:src/db/postgres_production_map/order_query/helpers.rs:345-384`

INV-SESSION-001, INV-ASSIGN-001 · PAIR-DE5ED85EF

## RACE-SHIFT-001 · Smena topshirish va davom ettirish

**PROTECTED** · STALE_READ · P1 · MEDIUM · PG · GAP-SHIFT-001

A `OP-PAUSE-001` · B `OP-RESUME-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Laminatsiya W1 active va yaroqli input. A worker_handoff bilan pause, W2 Mga biriktirilgan
**Sinxronlash.** W2ni oldin va A commitidan so‘ng qayta tayyorlash

1. B faol holatda Resume rejalasa rad
2. A WIPni aniq egasi bilan tekshiradi, worker_handoff yozadi va pausedga o‘tkazadi
3. B yangidan tayyorlaydi, queue va checkpoint tekshiradi
4. Mos bo‘lsa joriy kirimdan davom etadi

- A — Yaroqli handoff OK. B — Oldin rad, keyin faqat joriy shartlar bilan OK.
- **Kutiladi.** Shu jismoniy kirim ikkilanmaydi, oldingi actor tarixi saqlanadi
- **Kod yo‘lida.** Smenadagi safe freeze asl egani qoldiradi. Calendar guruhini almashtirishning o‘zi session egasini avtomatik almashtirishi isbotlanmadi
- **Nazorat.** Ishni muzlatish, ruxsatsiz W2, QR boshqa apparatda

`E:src/core/production_map/progress_session/service_progress_parts/build_laminatsiya_worker_transition.rs:14-50,70-143` · `E:src/core/production_map/queue/execution.rs:387-400` · `E:src/db/postgres_production_map/temporary_pause.rs:89-137`

INV-QUEUE-001, INV-SESSION-001, INV-WIP-001 · PAIR-97ABB3CB1

## RACE-ASSIGN-PUT-001 · Umumiy assignment saqlash Rezka o‘zgarishini bosadi

**STATICALLY_PROVEN** · LOST_UPDATE · P1 · HIGH · RUST · GAP-ASSIGN-PUT-001

A `OP-REZKA-ASSIGN-001` · B `OP-ASSIGN-001`. Admin, Brigader yoki Rezka masteri doirasida.

**Boshlanish.** Bir AppState, faol M1 va M2, W avval M1da. Ruxsatli umumiy PUT eski ro‘yxatni saqlab qolgan, A Rezka masteri M2ni qo‘shadi
**Sinxronlash.** B eski payload bilan guard oldida

1. A oldingi scope M1ni tekshiradi, M1+M2ni saqlab guardni qo‘yadi
2. B guard oladi va rolni normalize qiladi
3. B W kalitiga M1ni yozadi, previous_... taqqoslash yo‘q
4. Keyingi read M1

- A — OK. B — OK.
- **Kutiladi.** B eski to‘plamni qaytarayotganini aniqlash
- **Kod yo‘lida.** M2 jim yo‘qoladi. Guard yozuvni navbatlaydi, eski formani yangilamaydi
- **Nazorat.** Ikki master CAS, admin override, guruh o‘zgarmasligi

`E:src/http/handlers/admin/rezka_master.rs:225-305` · `E:src/http/handlers/admin/system/roles.rs:89-130` · `E:src/core/admin/service/roles.rs:62-75` · `E:src/store/role_store.rs:66-75`

INV-ASSIGN-001 · PAIR-95B50EFBC

## RACE-ASSIGN-CANCEL-001 · Vakolat olib tashlanayotganda Cancel Start

**POTENTIAL_RISK** · CHECK_THEN_ACT · P1 · HIGH · PG · GAP-ASSIGN-CANCEL-001

A `OP-ASSIGN-001` · B `OP-CANCEL-001`. Admin, Brigader yoki Rezka masteri doirasida | Aparatchi, Rezka masteri.

**Boshlanish.** Mos active ish, operator eski M huquqida. Bekor tokeni va checkpoint yaroqli. A generic PUT orqali Mni olib tashlay oladi
**Sinxronlash.** B assignedni o‘qigach apparat guarddan oldin kutadi

1. A queue guard bilan Wni Mdan olib JSONni saqlaydi
2. B apparat guard oladi
3. B storega eski assigned slice yuboradi, token va material snapshot o‘zgarmagan
4. B oldingi huquq bilan bekor qilishga urinadi

- A — OK. B — Eski scope bilan OK ehtimoli.
- **Kutiladi.** Vakolat qaysi paytda kuchda bo‘lishi aniqlansin. Darhol bekor bo‘lsa B rad
- **Kod yo‘lida.** B sessionni eski vakolat bilan qaytarishi mumkin. PG ichidagi assignments tekshiruvi materialga tegishli
- **Nazorat.** Oldindan olib tashlangan, xato token, A saqlashi bajarilmagan

`E:src/http/handlers/admin/production_maps/cancel_start.rs:17-35` · `E:src/core/production_map/cancel_start.rs:66-90` · `E:src/db/postgres_production_map/cancel_start.rs:174-196,263-268` · `E:src/http/handlers/admin/system/roles.rs:122-130`

INV-ASSIGN-001 · PAIR-27814C5A3

## RACE-ASSIGN-PAUSED-001 · Paused ishda mashinani olish siyosati

**BUSINESS_DECISION_REQUIRED** · STALE_READ · P2 · HIGH · PG · GAP-ASSIGN-PAUSED-001

A `OP-PAUSE-001` · B `OP-REZKA-ASSIGN-001`. Aparatchi, Rezka masteri, Brigader doirasida | Admin, Brigader yoki Rezka masteri doirasida.

**Boshlanish.** Rezka W, faol M1 va M2. A M1ni pauza qiladi. B oldingi ro‘yxat mos holda M1ni oladi
**Sinxronlash.** B active session queryni A commitidan keyin bajarsin

1. A paused holatni commit qiladi
2. B queue guard oladi, oldingi to‘plam mos
3. B removed apparatlar uchun active queryda paused chiqmaydi
4. B qolgan M2ni yozishi mumkin

- A — OK. B — Boshqa cheklov bo‘lmasa OK.
- **Kutiladi.** UNKNOWN. Paused, frozen, detached paytida topshirish qoidasi kerak
- **Kod yo‘lida.** Ochiq ish va assigned to‘plam turlicha. Bu amaldagi smena siyosatiga mos ham bo‘lishi mumkin
- **Nazorat.** Active rad, frozen, detached, boshqa operator Resume

`E:src/http/handlers/admin/rezka_master.rs:253-304` · `E:src/db/postgres_production_map/order_query/helpers.rs:345-379`

INV-SESSION-001, INV-ASSIGN-001 · PAIR-124E538C4
