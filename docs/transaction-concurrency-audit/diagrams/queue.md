# Ish, yakun va order boshqaruvi

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## APPROVE

**Muammoli yakunni tasdiqlash** · `OP-APPROVE-001` · `TX-APPROVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/completion-requests/decision → production_map_completion_request_decision
  ↓ Vakolat va muammoli yakun sababi yoki ochiq ariza
  ↓ Issue voqeasi. Approve bo‘lsa sessiya va qoldiq birga. Qaror payload UPDATE 1 ta satr talab qiladi
  ↓ 1
  1 [UNIT-70CEC8F96] BEGIN → resolve_completion_request_decision → COMMIT | Err → rollback
  ↓ Qarordan keyin order_status_detail xatosi durable natijani qaytarmaydi
  ↳ Request statusi, asl actor, session va stockni o‘qi
```

`E:src/db/postgres_production_map/completion/requests.rs:213-334`

`FAULT-DECISION-ZERO-001`

## REJECT

**Muammoli yakunni rad qilish** · `OP-REJECT-001` · `TX-REJECT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/completion-requests/decision → production_map_completion_request_decision
  ↓ Vakolat va muammoli yakun sababi yoki ochiq ariza
  ↓ Issue voqeasi. Approve bo‘lsa sessiya va qoldiq birga. Qaror payload UPDATE 1 ta satr talab qiladi
  ↓ 1
  1 [UNIT-70CEC8F96] BEGIN → resolve_completion_request_decision → COMMIT | Err → rollback
  ↓ Qarordan keyin order_status_detail xatosi durable natijani qaytarmaydi
  ↳ Request statusi, asl actor, session va stockni o‘qi
```

`E:src/db/postgres_production_map/completion/requests.rs:213-334`

## START

**Start, jumladan QR bilan kirimni band qilish** · `OP-START-001` · `TX-START-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1 → [faqat tegishli skan bo‘lsa 2, Err → warn]
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  2 [UNIT-E168FCADD] BEGIN → apply_scanned_roll_plan → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Active session, owner, claim, assignment va reja alohida o‘qilsin
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144` · `E:src/db/postgres_mini_order/order_edit.rs:503-682`

`FAULT-PLAN-001`, `FAULT-QUEUE-ACK-001`

## PAUSE

**Pauza yoki ishchi almashuvi** · `OP-PAUSE-001` · `TX-PAUSE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Latest event, worker, session ID va hozirgi state, WIP va kerakli bosma natijani o‘qi
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-QUEUE-ACK-001`

## FREEZE

**Joriy ishni muzlatish** · `OP-FREEZE-001` · `TX-FREEZE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Latest event, worker, session ID va hozirgi state, WIP va kerakli bosma natijani o‘qi
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

## DETACH

**Rulonni ajratish va davom ettiriladigan chiqim** · `OP-DETACH-001` · `TX-DETACH-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Latest event, worker, session ID va hozirgi state, WIP va kerakli bosma natijani o‘qi
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

## RESUME

**Pauzadagi ishni davom ettirish** · `OP-RESUME-001` · `TX-RESUME-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Latest event, worker, session ID va hozirgi state, WIP va kerakli bosma natijani o‘qi
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-QUEUE-ACK-001`

## MERGE

**Jarayondagi rulonlarni birlashtirish** · `OP-MERGE-001` · `TX-MERGE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Asosiy va qo‘shilgan QRlar, waste, egasi va lineage ni qayta ol
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-QUEUE-ACK-001`

## OUTPUT

**Rulonni yakunlab ishni faol qoldirish** · `OP-OUTPUT-001` · `TX-OUTPUT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Session, cycle, slot, output QR va printer natijasini ko‘r, bo‘sh cycle bilan qayta bosma
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-QUEUE-ACK-001`

## FINISH

**Ishni yakunlash, chiqim va tarixni yozish** · `OP-FINISH-001` · `TX-FINISH-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va guard. Biriktirma qayta o‘qiladi. Reja va mumkin bo‘lgan yorliq so‘rovlari tuziladi
  ↓ Order, apparat, event, from_state, WIP va qoldiq. Navbat, sessiya, progress, chiqim, tarix va lifecycle shartli ravishda bir TX
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Live signal → order_status_detail → ombor xabari → Startda alohida plan → chop va javob
  ↳ Session, latest event, output QRlar, journal, consumption va navbatni o‘qi
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-QUEUE-ACK-001`, `FAULT-FINISH-LATE-001`

## ISSUE

**Muammo bilan yakunlashga ruxsat so‘rash** · `OP-ISSUE-001` · `TX-ISSUE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/queue-action → production_map_queue_action
  ↓ Vakolat va muammoli yakun sababi yoki ochiq ariza
  ↓ Issue voqeasi. Approve bo‘lsa sessiya va qoldiq birga. Qaror payload UPDATE 1 ta satr talab qiladi
  ↓ 1
  1 [UNIT-03FFD2AA5] BEGIN → append_apparatus_queue_action_event → COMMIT | Err → rollback
  ↓ Qarordan keyin order_status_detail xatosi durable natijani qaytarmaydi
  ↳ Pending ro‘yxat, so‘rov actor va yakuniy qarorni ko‘r
```

`E:src/db/postgres_production_map_parts/maps.rs:388-408`

## HOLD

**Bosma tekshiruv joyini band qilish** · `OP-HOLD-001` · `TX-HOLD-001` · ALTERNATIVE_TX

```text
POST /v1/mobile/admin/production-maps/print-preflight → production_map_print_preflight
  ↓ Order, apparat, hold_id, kalit yoki oldingi revision
  ↓ Apparat va order qulfi. Hold yaratish yoki holatini revision bilan o‘zgartirish, queue holati
  ↓ 1 yoki 2
  1 [UNIT-596C735C9] BEGIN → put_with_event → COMMIT | Err → rollback
  2 [UNIT-AEE7F8D3D] BEGIN → update_with_event_checked → COMMIT | Err → rollback
  ↓ Haqiqiy hold holati va muddatini qayta so‘rash
  ↳ Hold ID, status va revisionni tekshir
```

`E:src/db/postgres_production_map/print_preflight.rs:80-141` · `E:src/db/postgres_production_map/print_preflight.rs:164-230`

## PREFLIGHT

**Bosma tekshiruvni boshlash, baholash, bekor qilish yoki qayta ochish** · `OP-PREFLIGHT-001` · `TX-PREFLIGHT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/print-preflight → production_map_print_preflight
  ↓ Order, apparat, hold_id, kalit yoki oldingi revision
  ↓ Apparat va order qulfi. Hold yaratish yoki holatini revision bilan o‘zgartirish, queue holati
  ↓ 1
  1 [UNIT-AEE7F8D3D] BEGIN → update_with_event_checked → COMMIT | Err → rollback
  ↓ Haqiqiy hold holati va muddatini qayta so‘rash
  ↳ Hold va joriy qarorni reload qil
```

`E:src/db/postgres_production_map/print_preflight.rs:164-230`

## BOSMA

**Bosma qoldig‘ini qayd qilish** · `OP-BOSMA-001` · `TX-BOSMA-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/bosma-astatka → production_map_bosma_astatka
  ↓ Hisobot va kutilgan sessiya
  ↓ Joriy sessiya qayta solishtiriladi. Tanlangan hisobot, chiqindi va session belgisi saqlanadi
  ↓ 1
  1 [UNIT-293A966D3] BEGIN → commit_report → COMMIT | Err → rollback
  ↓ Tarixdan tekshirish. Rezka request identifikatori alohida
  ↳ Ayni report_id, paint hamda intervalni o‘qi
```

`E:src/db/postgres_production_map/stage_execution.rs:134-151`

## LAM-SHIFT

**Laminatsiya smena qoldig‘i va yorliq** · `OP-LAM-SHIFT-001` · `TX-LAM-SHIFT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/laminatsiya-astatka → production_map_laminatsiya_astatka
  ↓ Qatlamlar, manbalar, chop sozlamasi
  ↓ Buyurtma va apparat, kalit, qoldiq yoki smena hisoboti va shartli WIP. Smenada queue helper bir tranzaksiyada
  ↓ 1
  1 [UNIT-4DC0AD9A7] BEGIN → commit_laminatsiya_astatka → COMMIT | Err → rollback
  ↓ Bosma yoki javob xatosida qayta chop qilishni saqlashdan ajratish
  ↳ Ayni request natijasi, source, qoldiq QR va printer statusini o‘qi
```

`E:src/db/postgres_production_map/lamination_astatka.rs:42-370`

## LAM

**Laminatsiya qoldig‘i hisoboti** · `OP-LAM-001` · `TX-LAM-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/laminatsiya-astatka → production_map_laminatsiya_astatka
  ↓ Hisobot va kutilgan sessiya
  ↓ Joriy sessiya qayta solishtiriladi. Tanlangan hisobot, chiqindi va session belgisi saqlanadi
  ↓ 1
  1 [UNIT-293A966D3] BEGIN → commit_report → COMMIT | Err → rollback
  ↓ Tarixdan tekshirish. Rezka request identifikatori alohida
  ↳ Hisobotlar ro‘yxati, interval va chiqindini tekshir. Shift yo‘liga almashtirib qayta jo‘natma
```

`E:src/db/postgres_production_map/stage_execution.rs:134-151`

## LAM-SETTING

**Laminatsiya yorlig‘i sozlamasi** · `OP-LAM-SETTING-001` · `TX-LAM-SETTING-001` · STMT

```text
PUT /v1/mobile/admin/production-maps/lamination-settings → production_map_lamination_settings
  ↓ Kiritilgan sozlama va vakolat
  ↓ Qolipda siyosat va engine hodisasi birga. Yorliq va paddon maydonlari COALESCE bilan bitta UPDATE
  ↓ 1
  1 [UNIT-56C503810] update → bitta SQL [implicit commit | abort]
  ↓ Oldingi amallar yangi siyosatni qaytadan ko‘rmasligi mumkin
  ↳ Har ikkala label flagni qayta o‘qi
```

`E:src/db/postgres_production_map/lamination_settings.rs:26-49`

## REMAINDER

**Qatlam bo‘yicha qoldiq va yorliq** · `OP-REMAINDER-001` · `TX-REMAINDER-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/layer-remainders → production_map_layer_remainders
  ↓ Qatlamlar, manbalar, chop sozlamasi
  ↓ Buyurtma va apparat, kalit, qoldiq yoki smena hisoboti va shartli WIP. Smenada queue helper bir tranzaksiyada
  ↓ 1
  1 [UNIT-596F4AE5A] BEGIN → record_layer_remainder → COMMIT | Err → rollback
  ↓ Bosma yoki javob xatosida qayta chop qilishni saqlashdan ajratish
  ↳ Ayni request natijasi, source, qoldiq QR va printer statusini o‘qi
```

`E:src/db/postgres_production_map/layer_remainder.rs:374-427`

## REZKA

**Rezka qoldig‘ini yozish** · `OP-REZKA-001` · `TX-REZKA-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/rezka-astatka → production_map_rezka_astatka
  ↓ Hisobot va kutilgan sessiya
  ↓ Joriy sessiya qayta solishtiriladi. Tanlangan hisobot, chiqindi va session belgisi saqlanadi
  ↓ 1
  1 [UNIT-3178EB5DF] BEGIN → commit_rezka_report → COMMIT | Err → rollback
  ↓ Tarixdan tekshirish. Rezka request identifikatori alohida
  ↳ Request ID bo‘yicha snapshot va hisobotni qayta ol
```

`E:src/db/postgres_production_map/stage_execution.rs:251-324`

## STAGE-FREEZE

**Bosqichni muzlatishni so‘rash** · `OP-STAGE-FREEZE-001` · `TX-STAGE-FREEZE-001` · ALTERNATIVE_TX

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Bosqich, global holat va ochiq sessiyalar
  ↓ Tarmoqqa ko‘ra control yozuvi yoki bevosita queue writer, ikkalasi ketma-ket emas
  ↓ 1 yoki 2
  1 [UNIT-A9CBA60F3] BEGIN → save_order_control_state → COMMIT | Err → rollback
  2 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Muzlash so‘rovi bilan yakunlangan to‘xtashni farqlash
  ↳ Global va local control, queue va targetni birga qayta ol
```

`E:src/db/postgres_production_map/order_control/helpers.rs:375-395` · `E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

## STAGE-CANCEL

**Bosqichni muzlatish talabini bekor qilish** · `OP-STAGE-CANCEL-001` · `TX-STAGE-CANCEL-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Bosqich, global holat va ochiq sessiyalar
  ↓ Tarmoqqa ko‘ra control yozuvi yoki bevosita queue writer, ikkalasi ketma-ket emas
  ↓ 1
  1 [UNIT-A9CBA60F3] BEGIN → save_order_control_state → COMMIT | Err → rollback
  ↓ Muzlash so‘rovi bilan yakunlangan to‘xtashni farqlash
  ↳ Global va local control, queue va targetni birga qayta ol
```

`E:src/db/postgres_production_map/order_control/helpers.rs:375-395`

## STAGE-THAW

**Bosqich muzini yechish** · `OP-STAGE-THAW-001` · `TX-STAGE-THAW-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Bosqich, global holat va ochiq sessiyalar
  ↓ Tarmoqqa ko‘ra control yozuvi yoki bevosita queue writer, ikkalasi ketma-ket emas
  ↓ 1
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Muzlash so‘rovi bilan yakunlangan to‘xtashni farqlash
  ↳ Global va local control, queue va targetni birga qayta ol
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

## EARLY

**Buyurtmani muddatidan oldin yopishni so‘rash** · `OP-EARLY-001` · `TX-EARLY-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Order, sessiyalar va preflightlar. Jarayon bo‘yicha eksklyuziv guard
  ↓ Boshqaruv hamda tegishli apparatlarni alohida commitlar bilan o‘zgartirish mumkin
  ↓ 1 → 2 × N → 1? yoki bir targetga bitta yozuv
  1 [UNIT-A9CBA60F3] BEGIN → save_order_control_state → COMMIT | Err → rollback
  2 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Oraliq holatni control, session va har apparatdan qayta olish
  ↳ Control, comment, closed_at va qolgan apparatlarni ko‘r
```

`E:src/db/postgres_production_map/order_control/helpers.rs:375-395` · `E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-STOP-STEP-001`

## ORDER-FREEZE

**Buyurtmani to‘xtatishni so‘rash** · `OP-ORDER-FREEZE-001` · `TX-ORDER-FREEZE-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Order, sessiyalar va preflightlar. Jarayon bo‘yicha eksklyuziv guard
  ↓ Boshqaruv hamda tegishli apparatlarni alohida commitlar bilan o‘zgartirish mumkin
  ↓ 1 → 2 × N → 1? yoki bir targetga bitta yozuv
  1 [UNIT-A9CBA60F3] BEGIN → save_order_control_state → COMMIT | Err → rollback
  2 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  ↓ Oraliq holatni control, session va har apparatdan qayta olish
  ↳ Global request, barcha session, hold va queue larni qayta ol
```

`E:src/db/postgres_production_map/order_control/helpers.rs:375-395` · `E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144`

`FAULT-STOP-STEP-001`

## ORDER-CANCEL

**Buyurtma to‘xtash so‘rovini qaytarish** · `OP-ORDER-CANCEL-001` · `TX-ORDER-CANCEL-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Bosqich, global holat va ochiq sessiyalar
  ↓ Tarmoqqa ko‘ra control yozuvi yoki bevosita queue writer, ikkalasi ketma-ket emas
  ↓ 1
  1 [UNIT-A9CBA60F3] BEGIN → save_order_control_state → COMMIT | Err → rollback
  ↓ Muzlash so‘rovi bilan yakunlangan to‘xtashni farqlash
  ↳ Global request, barcha session, hold va queue larni qayta ol
```

`E:src/db/postgres_production_map/order_control/helpers.rs:375-395`

## ORDER-THAW

**Buyurtma muzini yechish** · `OP-ORDER-THAW-001` · `TX-ORDER-THAW-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Order, sessiyalar va preflightlar. Jarayon bo‘yicha eksklyuziv guard
  ↓ Boshqaruv hamda tegishli apparatlarni alohida commitlar bilan o‘zgartirish mumkin
  ↓ 1 × N → 2, global thaw tarmog‘i
  1 [UNIT-10F3E16C0] BEGIN → put_apparatus_queue_states_with_event_and_progress → COMMIT | Err → rollback
  2 [UNIT-A9CBA60F3] BEGIN → save_order_control_state → COMMIT | Err → rollback
  ↓ Oraliq holatni control, session va har apparatdan qayta olish
  ↳ Global request, barcha session, hold va queue larni qayta ol
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:136-144` · `E:src/db/postgres_production_map/order_control/helpers.rs:375-395`

`FAULT-THAW-STEP-001`

## ORDER-DELETE

**Buyurtmani o‘chirish** · `OP-ORDER-DELETE-001` · `TX-ORDER-DELETE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/order-control → production_map_order_control
  ↓ Flow, xomashyo va ochilish tekshiruvi oldindan
  ↓ Order qulfi, yakun izlari, navbat va karta, bog‘liq orderni o‘chirish
  ↓ 1
  1 [UNIT-E45B346B5] BEGIN → delete_map_by_id → COMMIT | Err → rollback
  ↓ O‘chirilganligini va bog‘liqliklarni qayta so‘rash
  ↳ ID, raqam va lifecycle ni tekshir. Qayta delete yuborma
```

`E:src/db/postgres_production_map/catalog/catalog.rs:309-377`

## CORRECT

**QR chiqim partiyasini tuzatish** · `OP-CORRECT-001` · `TX-CORRECT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/progress-qr/correct → production_map_progress_batch_correct
  ↓ QR va joriy miqdor, rol
  ↓ Batch, o‘zgartirish tarixi, zarur bo‘lsa Rezka kadr va qolip hisobini yangilash
  ↓ 1
  1 [UNIT-7831232DC] BEGIN → correct_progress_batch → COMMIT | Err → rollback
  ↓ Jurnal, kadr va tarozini taqqoslash
  ↳ QR, revision, correction, joriy session va bosma faktini o‘qi
```

`E:src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:189-378`
