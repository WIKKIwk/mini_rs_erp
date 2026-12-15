# Modullararo bog‘liqliklar va o‘zgarish ta’siri

[Indeks](INDEX.md) · [Manba](SOURCES.md) · [Qarorlar](decisions.md) · [Testlar](TESTS.md) · [Xavflar](risks.md)

Har kartadagi “O‘zgarish ta’siri” dan 852 ta yo‘naltirilgan qoida havolasi olindi. 463 tasi boshqa modulga boradi, 274 ta alohida modul juftligi bor. A → B degani A o‘zgarsa B ni ham ko‘rib chiqish kerak. Bu oddiy funksiyalar chaqiruvi grafigidan kengroq. Obyekt, vakolat, joriy revision, tarix yoki teskari amal ham bog‘laydi. B → A mustaqil sanaladi.

## Muhim zanjirlar

| O‘zgaradigan obyekt | Kirish → umumiy qaror → qo‘shni oqim | Tekshiriladigan oqibat |
|---|---|---|
| Mijoz va mahsulot | [BR-CATALOG-009](rules/catalog.md#br-catalog-009) · [BR-CATALOG-002](rules/catalog.md#br-catalog-002) · [BR-PLAN-008](rules/plan.md#br-plan-008) · [BR-MAP-006](rules/map.md#br-map-006) | Combo mahsuloti bilan haqiqiy order mosligi, avval saqlangan mijoz va takror urinish. |
| Tashqi pending | [BR-MAP-014](rules/map.md#br-map-014) · [BR-MAP-015](rules/map.md#br-map-015) · [BR-MAP-007](rules/map.md#br-map-007) · [BR-MAP-016](rules/map.md#br-map-016) | Telegram tasdiqdan so‘ng pending saqlanishi, avtomatik va qo‘lda tugatishning bir xil ID si, tashqi jadval. Xabar xatosi oldingi commitga tenglashtirilmaydi. |
| Bosqich yoki alternativ uskuna | [BR-MAP-001](rules/map.md#br-map-001) · [BR-MAP-002](rules/map.md#br-map-002) · [BR-WIP-001](rules/wip.md#br-wip-001) · [BR-RUN-001](rules/run.md#br-run-001) · [BR-CANCEL-002](rules/cancel.md#br-cancel-002) | Boshlangan qism, keyingi yo‘l, eski skan va Start nazorati birga tekshiriladi. |
| Apparatdan apparatga | [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-MAP-010](rules/map.md#br-map-010) · [BR-MAP-011](rules/map.md#br-map-011) · [BR-PAUSE-002](rules/pause.md#br-pause-002) | Pending ko‘chirish bilan boshlangan ishni transfer qilish farqli. |
| Bosma qolipi | [BR-QOLIP-004](rules/qolip.md#br-qolip-004) · [BR-QOLIP-001](rules/qolip.md#br-qolip-001) · [BR-RUN-001](rules/run.md#br-run-001) · [BR-MAP-003](rules/map.md#br-map-003) · [BR-QOLIP-005](rules/qolip.md#br-qolip-005) · [BR-QOLIP-003](rules/qolip.md#br-qolip-003) | Qaytgan fizik to‘plam bilan tarixiy tanlovni aralashtirmaslik. |
| Smena | [BR-PAUSE-008](rules/pause.md#br-pause-008) · [BR-HISTORY-011](rules/history.md#br-history-011) · [BR-PAUSE-002](rules/pause.md#br-pause-002) · [BR-PAUSE-005](rules/pause.md#br-pause-005) · [BR-HISTORY-003](rules/history.md#br-history-003) | Qo‘ldan qo‘lga o‘tganda sessiya, output egasi va qayta pauza ruxsati. |
| Xomashyo | [BR-STOCK-006](rules/stock.md#br-stock-006) · [BR-PREP-012](rules/prep.md#br-prep-012) · [BR-PREP-014](rules/prep.md#br-prep-014) · [BR-FORMULA-008](rules/formula.md#br-formula-008) · [BR-BATCH-005](rules/batch.md#br-batch-005) · [BR-HISTORY-005](rules/history.md#br-history-005) | Ombor, master va rulon snapshoti, tasdiqdangina hisoblangan kirim. |
| Bichim | [BR-CUT-001](rules/cut.md#br-cut-001) · [BR-CUT-004](rules/cut.md#br-cut-004) · [BR-CUT-006](rules/cut.md#br-cut-006) · [BR-CUT-008](rules/cut.md#br-cut-008) · [BR-SPLIT-003](rules/split.md#br-split-003) · [BR-HISTORY-006](rules/history.md#br-history-006) | Birinchi da’vogar, haqiqiy rulon, EPC, kesish bosqichi va tarixiy netto. |
| Rulonni qaytarish | [BR-RUN-005](rules/run.md#br-run-005) · [BR-CANCEL-004](rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](rules/cancel.md#br-cancel-006) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) | Oxirgi claim bo‘lgan va boshqa faol input qolgan holatlarni ajrating. |
| Kadr va hisob | [BR-REZKA-002](rules/rezka.md#br-rezka-002) · [BR-QR-003](rules/qr.md#br-qr-003) · [BR-CALC-001](rules/calc.md#br-calc-001) · [BR-PADDON-009](rules/paddon.md#br-paddon-009) · [BR-HISTORY-002](rules/history.md#br-history-002) | Tuzatishdan so‘ng slot, QR, aktiv paddon va hisobotdagi qiymat. |
| Ish yakuni | [BR-RUN-007](rules/run.md#br-run-007) · [BR-MAP-012](rules/map.md#br-map-012) · [BR-CLOSE-001](rules/close.md#br-close-001) · [BR-CLOSE-002](rules/close.md#br-close-002) · [BR-CLOSE-004](rules/close.md#br-close-004) | Muqobil apparat hali faol, eski output allaqachon ishlatilgan yoki yangi ish boshlangan holatlar. |
| Sifat va chiqindi | [BR-REZKA-004](rules/rezka.md#br-rezka-004) · [BR-WASTE-005](rules/waste.md#br-waste-005) · [BR-WASTE-007](rules/waste.md#br-waste-007) · [BR-WASTE-008](rules/waste.md#br-waste-008) · [BR-WASTE-009](rules/waste.md#br-waste-009) | Manual kg, cycle, akt va qayta ochilgan quti mustaqil. |
| Tayyor mahsulot | [BR-PADDON-003](rules/paddon.md#br-paddon-003) · [BR-PADDON-006](rules/paddon.md#br-paddon-006) · [BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011) · [BR-CLOSE-003](rules/close.md#br-close-003) | Bir xil mahsulotni yakka va to‘plamda qabul qilish, keyin qayta ochish mumkinligi. |
| So‘rov va javob | [BR-ACCESS-014](rules/access.md#br-access-014) · [BR-SYNC-003](rules/sync.md#br-sync-003) · [BR-SYNC-004](rules/sync.md#br-sync-004) · [BR-SYNC-006](rules/sync.md#br-sync-006) · [BR-SYNC-013](rules/sync.md#br-sync-013) | Doira o‘zgarsa eski mexanizm orqali ma’lumot saqlanib qolmasligi. |

Bu zanjirlar tekshiruv yo‘nalishi. Masalan, har kirimga transfer yoki har buyurtmaga Telegram majburiy emas. Yo‘lga tegishli test va kodni karta orqali kuzating. Har modulning teskari havolasi izdagi “Boshqa murojaatlar” bilan to‘ldiriladi.
## Modul tanlash

| Ta’sir bo‘limi | Kartalar | Boshqa modulga | Boshqa moduldan |
|---|---|---|---|
| [ACCESS](#module-access) | [Rollar va ruxsatlar](rules/access.md) | 15 | 12 |
| [MACHINE](#module-machine) | [Uskuna va xodim](rules/machine.md) | 16 | 13 |
| [QUEUE](#module-queue) | [Navbat va reja](rules/queue.md) | 6 | 8 |
| [RUN](#module-run) | [Ish sikli](rules/run.md) | 18 | 18 |
| [PAUSE](#module-pause) | [Pauza va ijrochi almashuvi](rules/pause.md) | 12 | 11 |
| [CANCEL](#module-cancel) | [Start va skanni qaytarish](rules/cancel.md) | 10 | 8 |
| [CLOSE](#module-close) | [Yopish va qayta ochish](rules/close.md) | 10 | 11 |
| [MAP](#module-map) | [Xarita va buyurtma](rules/map.md) | 17 | 17 |
| [WIP](#module-wip) | [WIP va kelib chiqish](rules/wip.md) | 9 | 11 |
| [QR](#module-qr) | [QR va chop etish](rules/qr.md) | 9 | 12 |
| [REZKA](#module-rezka) | [Rezka natijalari](rules/rezka.md) | 9 | 10 |
| [MATERIAL](#module-material) | [Material va sarf](rules/material.md) | 10 | 16 |
| [CALC](#module-calc) | [Miqdor va hisob](rules/calc.md) | 8 | 13 |
| [HISTORY](#module-history) | [Tarix va jurnallar](rules/history.md) | 18 | 23 |
| [PREP](#module-prep) | [Tayyorlov ishlab chiqarishi](rules/prep.md) | 8 | 8 |
| [CUT](#module-cut) | [Tayyorlov kesimi](rules/cut.md) | 11 | 7 |
| [FORMULA](#module-formula) | [Retsept va reja](rules/formula.md) | 5 | 4 |
| [SPLIT](#module-split) | [Xomashyoni bo‘lish](rules/split.md) | 7 | 6 |
| [PADDON](#module-paddon) | [Paddon va ombor chegarasi](rules/paddon.md) | 10 | 10 |
| [QOLIP](#module-qolip) | [Qolip aylanishi](rules/qolip.md) | 6 | 8 |
| [WASTE](#module-waste) | [Chiqindi](rules/waste.md) | 5 | 7 |
| [METAL](#module-metal) | [Metalayzer](rules/metal.md) | 2 | 1 |
| [PAINT](#module-paint) | [Bo‘yoq qaytarish](rules/paint.md) | 5 | 5 |
| [SYNC](#module-sync) | [Aloqa va sinxronlash](rules/sync.md) | 9 | 14 |
| [BATCH](#module-batch) | [Tarozi, kirim va partiya](rules/batch.md) | 6 | 5 |
| [STOCK](#module-stock) | [Xomashyo va inventar harakati](rules/stock.md) | 9 | 11 |
| [TRAIN](#module-train) | [O‘quv buyurtmalari](rules/train.md) | 8 | 1 |
| [PLAN](#module-plan) | [Hisob andozasi va birgalikdagi bosma](rules/plan.md) | 8 | 2 |
| [CATALOG](#module-catalog) | [Mahsulot va guruh chegarasi](rules/catalog.md) | 8 | 2 |

## Module-ACCESS

**[Rollar va ruxsatlar](rules/access.md)** · [Kirish va DB](trace/access.md) · [Testlar](coverage/access.md)

Rol yoki grantni o‘zgartirganda avval native chegara, tayinlangan paket va V2 profilini tekshiring. Keyin eski bearer, yangi login va boshqa ref bilan bitta URLni qaytaring.

- **Boshlash joyi** [BR-ACCESS-001](rules/access.md#br-access-001) · [BR-ACCESS-008](rules/access.md#br-access-008) · [BR-ACCESS-014](rules/access.md#br-access-014) · [BR-SYNC-004](rules/sync.md#br-sync-004)
- **Birinchi tekshiruv** [BR-ACCESS-001](coverage/access.md#br-access-001) → [`custom_roles_cannot_give_metalayzer_stock_or_admin_powers`:133](../../tests/metalayzer_role.rs#L133) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [QR](#module-qr) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PREP](#module-prep) · [CUT](#module-cut) · [QOLIP](#module-qolip) · [WASTE](#module-waste) · [SYNC](#module-sync) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [WIP](#module-wip) · [QR](#module-qr) · [HISTORY](#module-history) · [PREP](#module-prep) · [WASTE](#module-waste) · [SYNC](#module-sync) · [PLAN](#module-plan) · [CATALOG](#module-catalog)

## Module-MACHINE

**[Uskuna va xodim](rules/machine.md)** · [Kirish va DB](trace/machine.md) · [Testlar](coverage/machine.md)

Canonical ID, hayot sikli, tayinlov va label siyosati turli maqsadlarda ishlatiladi. Ko‘rinadigan nom almashganda eski QR, ayni mashina va xaritadagi joy saqlanishini tekshiring.

- **Boshlash joyi** [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-MACHINE-007](rules/machine.md#br-machine-007) · [BR-MACHINE-011](rules/machine.md#br-machine-011) · [BR-WIP-001](rules/wip.md#br-wip-001)
- **Birinchi tekshiruv** [BR-MACHINE-002](coverage/machine.md#br-machine-002) → [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices`:171](../../src/http/admin_route_tests/rezka_master.rs#L171) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [QUEUE](#module-queue) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [WASTE](#module-waste) · [SYNC](#module-sync) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [QUEUE](#module-queue) · [RUN](#module-run) · [CANCEL](#module-cancel) · [MAP](#module-map) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [WASTE](#module-waste) · [SYNC](#module-sync) · [STOCK](#module-stock) · [TRAIN](#module-train) · [PLAN](#module-plan)

## Module-QUEUE

**[Navbat va reja](rules/queue.md)** · [Kirish va DB](trace/queue.md) · [Testlar](coverage/queue.md)

Ko‘rinadigan ro‘yxatni qayta tartiblashda faol bandlik, birinchi paused, pastdagi pending, eski cursor va Start qarorini bir xil ma’lumot bilan solishtiring.

- **Boshlash joyi** [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-QUEUE-004](rules/queue.md#br-queue-004) · [BR-PAUSE-004](rules/pause.md#br-pause-004) · [BR-SYNC-001](rules/sync.md#br-sync-001)
- **Birinchi tekshiruv** [BR-QUEUE-004](coverage/queue.md#br-queue-004) → [`canonical_delta_when_clamped_by_active_order_never_violates_barrier`:382](../../src/core/production_map/sequence_move.rs#L382) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [MAP](#module-map) · [SYNC](#module-sync)
- **Bu yerga murojaat qiladigan modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [MAP](#module-map) · [MATERIAL](#module-material) · [CUT](#module-cut) · [SYNC](#module-sync)

## Module-RUN

**[Ish sikli](rules/run.md)** · [Kirish va DB](trace/run.md) · [Testlar](coverage/run.md)

Startga qo‘shilgan shart Pause, Preflight va Resume da ham qayerda chaqirilishini toping. Complete natijasini QR, navbat va umumiy order yakuni bilan alohida solishtiring.

- **Boshlash joyi** [BR-RUN-001](rules/run.md#br-run-001) · [BR-RUN-007](rules/run.md#br-run-007) · [BR-MAP-012](rules/map.md#br-map-012) · [BR-SYNC-006](rules/sync.md#br-sync-006)
- **Birinchi tekshiruv** [BR-RUN-007](coverage/run.md#br-run-007) → [`laminatsiya_complete_keeps_state_successful_when_progress_print_fails`:889](../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L889) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [QOLIP](#module-qolip) · [WASTE](#module-waste) · [PAINT](#module-paint) · [SYNC](#module-sync)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [QOLIP](#module-qolip) · [WASTE](#module-waste) · [PAINT](#module-paint) · [SYNC](#module-sync) · [TRAIN](#module-train)

## Module-PAUSE

**[Pauza va ijrochi almashuvi](rules/pause.md)** · [Kirish va DB](trace/pause.md) · [Testlar](coverage/pause.md)

Oddiy, temporary va re-pause yo‘llari bir xil paused ko‘rinishi mumkin. Marker, egasi, output va uskunada qolgan input farqini har birida tekshiring.

- **Boshlash joyi** [BR-PAUSE-001](rules/pause.md#br-pause-001) · [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-006](rules/pause.md#br-pause-006) · [BR-PAUSE-008](rules/pause.md#br-pause-008)
- **Birinchi tekshiruv** [BR-PAUSE-003](coverage/pause.md#br-pause-003) → [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state`:522](../../tests/temporary_pause.rs#L522) · o‘tgan
- **Bog‘liq modullar** [QUEUE](#module-queue) · [RUN](#module-run) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [QOLIP](#module-qolip) · [SYNC](#module-sync)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [CLOSE](#module-close) · [MAP](#module-map) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [CUT](#module-cut) · [QOLIP](#module-qolip)

## Module-CANCEL

**[Start va skanni qaytarish](rules/cancel.md)** · [Kirish va DB](trace/cancel.md) · [Testlar](coverage/cancel.md)

Checkpointga yangi maydon qo‘shilsa oldingi Start, overlay, qaytarish receipt va so‘nggi skan uchun qayta tiklanadigan resurslarni solishtiring.

- **Boshlash joyi** [BR-CANCEL-002](rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](rules/cancel.md#br-cancel-006)
- **Birinchi tekshiruv** [BR-CANCEL-001](coverage/cancel.md#br-cancel-001) → [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely`:232](../../tests/cancel_start.rs#L232) · bajarilganligi va chegarasi qamrovda
- **Bog‘liq modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [MAP](#module-map) · [WIP](#module-wip) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [SYNC](#module-sync) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [PAUSE](#module-pause) · [MAP](#module-map) · [WIP](#module-wip) · [MATERIAL](#module-material)

## Module-CLOSE

**[Yopish va qayta ochish](rules/close.md)** · [Kirish va DB](trace/close.md) · [Testlar](coverage/close.md)

Tugatilgan ishni qayta ochganda keyingi iste’molchi, yakuniy ombor kirimi, qoldiq va yangi ijrochining continuation tokenini tekshiring.

- **Boshlash joyi** [BR-CLOSE-001](rules/close.md#br-close-001) · [BR-CLOSE-003](rules/close.md#br-close-003) · [BR-CLOSE-004](rules/close.md#br-close-004) · [BR-PADDON-011](rules/paddon.md#br-paddon-011)
- **Birinchi tekshiruv** [BR-CLOSE-004](coverage/close.md#br-close-004) → [`rezka_master_can_reopen_and_reclose_eligible_cutting_work`:323](../../tests/work_reactivation.rs#L323) · bajarilganligi va chegarasi qamrovda
- **Bog‘liq modullar** [ACCESS](#module-access) · [RUN](#module-run) · [PAUSE](#module-pause) · [MAP](#module-map) · [WIP](#module-wip) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [PAINT](#module-paint)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [MAP](#module-map) · [WIP](#module-wip) · [REZKA](#module-rezka) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [QOLIP](#module-qolip) · [PAINT](#module-paint)

## Module-MAP

**[Xarita va buyurtma](rules/map.md)** · [Kirish va DB](trace/map.md) · [Testlar](coverage/map.md)

Xaritadan bosqichni olishdan oldin boshlangan occurrence, muqobil yo‘l va eski Waiting WIP ni toping. Freeze yoki early close o‘zgarishida qo‘shni bosqich nazoratini ham tekshiring.

- **Boshlash joyi** [BR-MAP-001](rules/map.md#br-map-001) · [BR-MAP-003](rules/map.md#br-map-003) · [BR-MAP-012](rules/map.md#br-map-012) · [BR-WIP-001](rules/wip.md#br-wip-001)
- **Birinchi tekshiruv** [BR-MAP-001](coverage/map.md#br-map-001) → [`started_stage_is_immutable_but_future_stage_can_be_replaced`:75](../../src/core/production_map/tests/map_edit.rs#L75) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [WIP](#module-wip) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [QOLIP](#module-qolip) · [SYNC](#module-sync) · [STOCK](#module-stock) · [PLAN](#module-plan) · [CATALOG](#module-catalog)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [WIP](#module-wip) · [CALC](#module-calc) · [HISTORY](#module-history) · [CUT](#module-cut) · [PADDON](#module-paddon) · [QOLIP](#module-qolip) · [SYNC](#module-sync) · [TRAIN](#module-train) · [PLAN](#module-plan) · [CATALOG](#module-catalog)

## Module-WIP

**[WIP va kelib chiqish](rules/wip.md)** · [Kirish va DB](trace/wip.md) · [Testlar](coverage/wip.md)

Manba va nishonni almashtirish lookup, Start, Merge, Resume hamda QR tarixiga ta’sir qiladi. Ikki marta uchraydigan apparat va opening manbasini ajrating.

- **Boshlash joyi** [BR-WIP-001](rules/wip.md#br-wip-001) · [BR-WIP-002](rules/wip.md#br-wip-002) · [BR-RUN-005](rules/run.md#br-run-005) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005)
- **Birinchi tekshiruv** [BR-WIP-001](coverage/wip.md#br-wip-001) → [`repeated_canonical_destination_cannot_choose_an_occurrence`:110](../../src/core/production_map/wip_route_tests.rs#L110) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [RUN](#module-run) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [QR](#module-qr) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon)
- **Bu yerga murojaat qiladigan modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [QR](#module-qr) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [TRAIN](#module-train)

## Module-QR

**[QR va chop etish](rules/qr.md)** · [Kirish va DB](trace/qr.md) · [Testlar](coverage/qr.md)

Rulon qiymatini tuzatganda dastlabki QR, kelib chiqish, slot, qoldiq, keyingi reprint va statistikani bir xil batch ID bo‘yicha tekshiring.

- **Boshlash joyi** [BR-QR-002](rules/qr.md#br-qr-002) · [BR-QR-003](rules/qr.md#br-qr-003) · [BR-REZKA-002](rules/rezka.md#br-rezka-002) · [BR-HISTORY-002](rules/history.md#br-history-002)
- **Birinchi tekshiruv** [BR-QR-003](coverage/qr.md#br-qr-003) → [`correction_refreshes_rezka_measurements_without_replacing_slot_identity_or_waste`:257](../../src/core/production_map/progress_session/service_progress_correction.rs#L257) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [RUN](#module-run) · [WIP](#module-wip) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [QOLIP](#module-qolip)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [WIP](#module-wip) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [CUT](#module-cut) · [SPLIT](#module-split) · [PADDON](#module-paddon) · [QOLIP](#module-qolip) · [STOCK](#module-stock)

## Module-REZKA

**[Rezka natijalari](rules/rezka.md)** · [Kirish va DB](trace/rezka.md) · [Testlar](coverage/rezka.md)

Kadrlar soni, vazn yoki chiqindini o‘zgartirishda issue, peremotka, qayta ochilgan slot va ikkinchi kelgan so‘rovni ajrating.

- **Boshlash joyi** [BR-REZKA-001](rules/rezka.md#br-rezka-001) · [BR-REZKA-002](rules/rezka.md#br-rezka-002) · [BR-REZKA-004](rules/rezka.md#br-rezka-004) · [BR-PADDON-003](rules/paddon.md#br-paddon-003)
- **Birinchi tekshiruv** [BR-REZKA-002](coverage/rezka.md#br-rezka-002) → [`single_rezka_frame_prints_without_paddon_and_replay_creates_nothing`:219](../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L219) · o‘tgan
- **Bog‘liq modullar** [RUN](#module-run) · [PAUSE](#module-pause) · [CLOSE](#module-close) · [QR](#module-qr) · [CALC](#module-calc) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [WASTE](#module-waste) · [SYNC](#module-sync)
- **Bu yerga murojaat qiladigan modullar** [RUN](#module-run) · [PAUSE](#module-pause) · [CLOSE](#module-close) · [MAP](#module-map) · [QR](#module-qr) · [CALC](#module-calc) · [HISTORY](#module-history) · [SPLIT](#module-split) · [PADDON](#module-paddon) · [WASTE](#module-waste)

## Module-MATERIAL

**[Material va sarf](rules/material.md)** · [Kirish va DB](trace/material.md) · [Testlar](coverage/material.md)

Uskuna siyosati, biriktirish, yetkazib berish, skan va sarf alohida. Tayinlov o‘chgan yoki oldingi ishga yangi material kirgan holatni qayta tekshiring.

- **Boshlash joyi** [BR-MATERIAL-001](rules/material.md#br-material-001) · [BR-MATERIAL-002](rules/material.md#br-material-002) · [BR-MATERIAL-005](rules/material.md#br-material-005) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003)
- **Birinchi tekshiruv** [BR-MATERIAL-005](coverage/material.md#br-material-005) → [`additional_raw_material_is_only_received_by_assigned_worker_while_order_is_active`:1955](../../src/core/production_map/tests/service_flow.rs#L1955) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [QR](#module-qr) · [CALC](#module-calc) · [SPLIT](#module-split) · [PADDON](#module-paddon) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [QR](#module-qr) · [CALC](#module-calc) · [SPLIT](#module-split) · [QOLIP](#module-qolip) · [SYNC](#module-sync) · [BATCH](#module-batch) · [STOCK](#module-stock) · [TRAIN](#module-train) · [CATALOG](#module-catalog)

## Module-CALC

**[Miqdor va hisob](rules/calc.md)** · [Kirish va DB](trace/calc.md) · [Testlar](coverage/calc.md)

Formula yoki yaxlitlash o‘zgarsa oldin saqlangan bobina siyosati, metraj, null, chegaradagi nol va jami statistikani alohida tekshiring.

- **Boshlash joyi** [BR-CALC-001](rules/calc.md#br-calc-001) · [BR-CALC-002](rules/calc.md#br-calc-002) · [BR-PADDON-009](rules/paddon.md#br-paddon-009) · [BR-HISTORY-006](rules/history.md#br-history-006)
- **Birinchi tekshiruv** [BR-CALC-001](coverage/calc.md#br-calc-001) → [`invalid_weights_and_core_larger_than_gross_are_unknown`:215](../../src/core/production_map/paddon/weights.rs#L215) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [MAP](#module-map) · [WIP](#module-wip) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PAINT](#module-paint)
- **Bu yerga murojaat qiladigan modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PADDON](#module-paddon) · [PAINT](#module-paint) · [BATCH](#module-batch) · [PLAN](#module-plan)

## Module-HISTORY

**[Tarix va jurnallar](rules/history.md)** · [Kirish va DB](trace/history.md) · [Testlar](coverage/history.md)

O‘qish modelini o‘zgartirishda joriy ma’lumotni tarixga ko‘chirmang. Bir xil EPC, boshqa master, kechikkan tuzatish, cursor va vaqt chegarasini sinang.

- **Boshlash joyi** [BR-HISTORY-002](rules/history.md#br-history-002) · [BR-HISTORY-003](rules/history.md#br-history-003) · [BR-HISTORY-005](rules/history.md#br-history-005) · [BR-HISTORY-006](rules/history.md#br-history-006)
- **Birinchi tekshiruv** [BR-HISTORY-006](coverage/history.md#br-history-006) → [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages`:21](../../tests/preparation_production_journal.rs#L21) · bajarilganligi va chegarasi qamrovda
- **Bog‘liq modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [CALC](#module-calc) · [PREP](#module-prep) · [CUT](#module-cut) · [FORMULA](#module-formula) · [SPLIT](#module-split) · [WASTE](#module-waste) · [PAINT](#module-paint) · [SYNC](#module-sync) · [BATCH](#module-batch)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [CALC](#module-calc) · [PREP](#module-prep) · [CUT](#module-cut) · [FORMULA](#module-formula) · [SPLIT](#module-split) · [PADDON](#module-paddon) · [PAINT](#module-paint) · [SYNC](#module-sync) · [BATCH](#module-batch) · [STOCK](#module-stock) · [TRAIN](#module-train) · [PLAN](#module-plan) · [CATALOG](#module-catalog)

## Module-PREP

**[Tayyorlov ishlab chiqarishi](rules/prep.md)** · [Kirish va DB](trace/prep.md) · [Testlar](coverage/prep.md)

Mas’uliyat yoki ombor almashtirilganda login, retsept, material sarfi, kirimni qaytarish va tarixiy owner chegaralarini qayta ko‘ring.

- **Boshlash joyi** [BR-PREP-005](rules/prep.md#br-prep-005) · [BR-PREP-007](rules/prep.md#br-prep-007) · [BR-PREP-013](rules/prep.md#br-prep-013) · [BR-PREP-014](rules/prep.md#br-prep-014)
- **Birinchi tekshiruv** [BR-PREP-015](coverage/prep.md#br-prep-015) → [`receipt retry survives lost response and keeps request id`:116](../../../accord_mobile_v2/test/preparation_test.dart#L116) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [HISTORY](#module-history) · [CUT](#module-cut) · [FORMULA](#module-formula) · [SPLIT](#module-split) · [PADDON](#module-paddon) · [SYNC](#module-sync) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [HISTORY](#module-history) · [CUT](#module-cut) · [FORMULA](#module-formula) · [PADDON](#module-paddon) · [SYNC](#module-sync) · [BATCH](#module-batch) · [STOCK](#module-stock)

## Module-CUT

**[Tayyorlov kesimi](rules/cut.md)** · [Kirish va DB](trace/cut.md) · [Testlar](coverage/cut.md)

Bichimda ishchi va master alohida saqlanadi. Start poygasi, Pause, DetachRoll, yangi Resume va haqiqatda yozilgan rulonlar sonini tekshiring.

- **Boshlash joyi** [BR-CUT-004](rules/cut.md#br-cut-004) · [BR-CUT-006](rules/cut.md#br-cut-006) · [BR-CUT-008](rules/cut.md#br-cut-008) · [BR-HISTORY-005](rules/history.md#br-history-005)
- **Birinchi tekshiruv** [BR-CUT-004](coverage/cut.md#br-cut-004) → [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls`:303](../../src/http/admin_route_tests/preparation_orders.rs#L303) · bajarilganligi va chegarasi qamrovda
- **Bog‘liq modullar** [QUEUE](#module-queue) · [PAUSE](#module-pause) · [MAP](#module-map) · [QR](#module-qr) · [HISTORY](#module-history) · [PREP](#module-prep) · [FORMULA](#module-formula) · [SPLIT](#module-split) · [WASTE](#module-waste) · [SYNC](#module-sync) · [BATCH](#module-batch)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [HISTORY](#module-history) · [PREP](#module-prep) · [FORMULA](#module-formula) · [SPLIT](#module-split) · [WASTE](#module-waste) · [PLAN](#module-plan)

## Module-FORMULA

**[Retsept va reja](rules/formula.md)** · [Kirish va DB](trace/formula.md) · [Testlar](coverage/formula.md)

Shnekni almashtirishda tanlangan variant, qolgan asos, qo‘shimchalar, aniq ombor va ilgari bosilgan rulondagi nusxani tekshiring.

- **Boshlash joyi** [BR-FORMULA-002](rules/formula.md#br-formula-002) · [BR-FORMULA-005](rules/formula.md#br-formula-005) · [BR-FORMULA-008](rules/formula.md#br-formula-008) · [BR-HISTORY-006](rules/history.md#br-history-006)
- **Birinchi tekshiruv** [BR-FORMULA-007](coverage/formula.md#br-formula-007) → [`estimated kg display rounds hundredths without a false zero`:83](../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L83) · o‘tgan
- **Bog‘liq modullar** [HISTORY](#module-history) · [PREP](#module-prep) · [CUT](#module-cut) · [SYNC](#module-sync) · [BATCH](#module-batch)
- **Bu yerga murojaat qiladigan modullar** [HISTORY](#module-history) · [PREP](#module-prep) · [CUT](#module-cut) · [BATCH](#module-batch)

## Module-SPLIT

**[Xomashyoni bo‘lish](rules/split.md)** · [Kirish va DB](trace/split.md) · [Testlar](coverage/split.md)

Parent, bolalar, qoldiq va yorliq bir-biriga bog‘liq. Ayni request va o‘zgargan vazn, boshqa rol, eski placement hamda qayta chopni solishtiring.

- **Boshlash joyi** [BR-SPLIT-002](rules/split.md#br-split-002) · [BR-SPLIT-004](rules/split.md#br-split-004) · [BR-SPLIT-005](rules/split.md#br-split-005) · [BR-SPLIT-006](rules/split.md#br-split-006)
- **Birinchi tekshiruv** [BR-SPLIT-004](coverage/split.md#br-split-004) → [`raw_material_split_recorded_issue_requires_unchanged_measurements`:3](../../src/core/raw_material_split_tests.rs#L3) · o‘tgan
- **Bog‘liq modullar** [QR](#module-qr) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [CUT](#module-cut) · [PADDON](#module-paddon) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [MATERIAL](#module-material) · [HISTORY](#module-history) · [PREP](#module-prep) · [CUT](#module-cut) · [PADDON](#module-paddon) · [METAL](#module-metal)

## Module-PADDON

**[Paddon va ombor chegarasi](rules/paddon.md)** · [Kirish va DB](trace/paddon.md) · [Testlar](coverage/paddon.md)

Ishlab chiqarish, material va qolip paddonlarini ajrating. Bir turdagi qulf yoki qabulni boshqasida avtomatik qo‘llamang. Yakka WIP va umumiy receiptni solishtiring.

- **Boshlash joyi** [BR-PADDON-006](rules/paddon.md#br-paddon-006) · [BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011) · [BR-PADDON-014](rules/paddon.md#br-paddon-014) · [BR-QOLIP-012](rules/qolip.md#br-qolip-012)
- **Birinchi tekshiruv** [BR-PADDON-010](coverage/paddon.md#br-paddon-010) → [`werka_paddon_receipt_requires_auth_and_exact_role`:8](../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · o‘tgan
- **Bog‘liq modullar** [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [CALC](#module-calc) · [HISTORY](#module-history) · [PREP](#module-prep) · [SPLIT](#module-split) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [CLOSE](#module-close) · [MAP](#module-map) · [WIP](#module-wip) · [QR](#module-qr) · [REZKA](#module-rezka) · [MATERIAL](#module-material) · [PREP](#module-prep) · [SPLIT](#module-split)

## Module-QOLIP

**[Qolip aylanishi](rules/qolip.md)** · [Kirish va DB](trace/qolip.md) · [Testlar](coverage/qolip.md)

To‘plam va jismoniy qolip turli obyektlar. Checkout, freeze, qaytarish va Resume zanjirida muqobil set yoki extension eskirishi mumkin.

- **Boshlash joyi** [BR-QOLIP-001](rules/qolip.md#br-qolip-001) · [BR-QOLIP-003](rules/qolip.md#br-qolip-003) · [BR-QOLIP-005](rules/qolip.md#br-qolip-005) · [BR-QOLIP-011](rules/qolip.md#br-qolip-011)
- **Birinchi tekshiruv** [BR-QOLIP-003](coverage/qolip.md#br-qolip-003) → [`physical_qolip_return_requires_full_reacquisition_before_resuming`:8](../../src/core/production_map/tests/qolip_returns.rs#L8) · o‘tgan
- **Bog‘liq modullar** [RUN](#module-run) · [PAUSE](#module-pause) · [CLOSE](#module-close) · [MAP](#module-map) · [QR](#module-qr) · [MATERIAL](#module-material)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [RUN](#module-run) · [PAUSE](#module-pause) · [MAP](#module-map) · [QR](#module-qr) · [SYNC](#module-sync) · [PLAN](#module-plan) · [CATALOG](#module-catalog)

## Module-WASTE

**[Chiqindi](rules/waste.md)** · [Kirish va DB](trace/waste.md) · [Testlar](coverage/waste.md)

Bir progress va oldingi qo‘lda kiritilgan kg ikki marta yozilmasligini tekshiring. Sikl, muhr, tarozi, ombor va resetdan keyingi yangi siklni ajrating.

- **Boshlash joyi** [BR-WASTE-005](rules/waste.md#br-waste-005) · [BR-WASTE-006](rules/waste.md#br-waste-006) · [BR-WASTE-008](rules/waste.md#br-waste-008) · [BR-WASTE-009](rules/waste.md#br-waste-009)
- **Birinchi tekshiruv** [BR-WASTE-005](coverage/waste.md#br-waste-005) → [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted`:102](../../src/db/postgres_production_map/waste.rs#L102) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [REZKA](#module-rezka) · [CUT](#module-cut)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [RUN](#module-run) · [REZKA](#module-rezka) · [HISTORY](#module-history) · [CUT](#module-cut) · [STOCK](#module-stock)

## Module-METAL

**[Metalayzer](rules/metal.md)** · [Kirish va DB](trace/metal.md) · [Testlar](coverage/metal.md)

Barcode va ombor doirasini tasdiqlashdan oldin va keyin tekshiring. Takroriy metallash asl kg yoki rezervatsiyani siljitmasligi zarur.

- **Boshlash joyi** [BR-METAL-001](rules/metal.md#br-metal-001) · [BR-METAL-002](rules/metal.md#br-metal-002) · [BR-STOCK-014](rules/stock.md#br-stock-014)
- **Birinchi tekshiruv** [BR-METAL-002](coverage/metal.md#br-metal-002) → [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock`:274](../../tests/metalayzer.rs#L274) · o‘tgan
- **Bog‘liq modullar** [SPLIT](#module-split) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [STOCK](#module-stock)

## Module-PAINT

**[Bo‘yoq qaytarish](rules/paint.md)** · [Kirish va DB](trace/paint.md) · [Testlar](coverage/paint.md)

Rasm egasi, rasxot, astatka va yakunni qayd etgan shaxsni solishtiring. Faqat rasm bilan va qiymatlar bilan yuborilgan ikki yo‘lni ajrating.

- **Boshlash joyi** [BR-PAINT-001](rules/paint.md#br-paint-001) · [BR-PAINT-002](rules/paint.md#br-paint-002) · [BR-PAINT-004](rules/paint.md#br-paint-004) · [BR-RUN-007](rules/run.md#br-run-007)
- **Birinchi tekshiruv** [BR-PAINT-003](coverage/paint.md#br-paint-003) → [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once`:132](../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · o‘tgan
- **Bog‘liq modullar** [RUN](#module-run) · [CLOSE](#module-close) · [CALC](#module-calc) · [HISTORY](#module-history) · [TRAIN](#module-train)
- **Bu yerga murojaat qiladigan modullar** [RUN](#module-run) · [CLOSE](#module-close) · [CALC](#module-calc) · [HISTORY](#module-history) · [TRAIN](#module-train)

## Module-SYNC

**[Aloqa va sinxronlash](rules/sync.md)** · [Kirish va DB](trace/sync.md) · [Testlar](coverage/sync.md)

Bir xil revisiondagi boshqa tayinlov yoki server eski cache dan foydalanmasligini tekshiring. Commit, bildirishnoma va keyingi GET uch xil natija beradi.

- **Boshlash joyi** [BR-SYNC-002](rules/sync.md#br-sync-002) · [BR-SYNC-003](rules/sync.md#br-sync-003) · [BR-SYNC-004](rules/sync.md#br-sync-004) · [BR-SYNC-006](rules/sync.md#br-sync-006)
- **Birinchi tekshiruv** [BR-SYNC-004](coverage/sync.md#br-sync-004) → [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope`:19](../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [MAP](#module-map) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PREP](#module-prep) · [QOLIP](#module-qolip)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [QUEUE](#module-queue) · [RUN](#module-run) · [PAUSE](#module-pause) · [CANCEL](#module-cancel) · [MAP](#module-map) · [REZKA](#module-rezka) · [HISTORY](#module-history) · [PREP](#module-prep) · [CUT](#module-cut) · [FORMULA](#module-formula) · [STOCK](#module-stock) · [TRAIN](#module-train)

## Module-BATCH

**[Tarozi, kirim va partiya](rules/batch.md)** · [Kirish va DB](trace/batch.md) · [Testlar](coverage/batch.md)

EPC tayyorlash, jismoniy chop, receipt submit, stock va active batchning har biri boshqa vaqtda o‘zgarishi mumkin. Oldingi bosilgan nusxani tekshiring.

- **Boshlash joyi** [BR-BATCH-004](rules/batch.md#br-batch-004) · [BR-BATCH-005](rules/batch.md#br-batch-005) · [BR-BATCH-006](rules/batch.md#br-batch-006) · [BR-HISTORY-005](rules/history.md#br-history-005)
- **Birinchi tekshiruv** [BR-BATCH-004](coverage/batch.md#br-batch-004) → [`rps_batch_rejects_stale_print_context_before_any_side_effect`:288](../../src/http/gscale_route_tests/rps_batch.rs#L288) · o‘tgan
- **Bog‘liq modullar** [MATERIAL](#module-material) · [CALC](#module-calc) · [HISTORY](#module-history) · [PREP](#module-prep) · [FORMULA](#module-formula) · [STOCK](#module-stock)
- **Bu yerga murojaat qiladigan modullar** [HISTORY](#module-history) · [CUT](#module-cut) · [FORMULA](#module-formula) · [STOCK](#module-stock) · [CATALOG](#module-catalog)

## Module-STOCK

**[Xomashyo va inventar harakati](rules/stock.md)** · [Kirish va DB](trace/stock.md) · [Testlar](coverage/stock.md)

Joylashuv va egalik o‘zgarsa transfer, boshqa ombor qabul qilishi, tayyorlovga tushish, band barcode va correction tarixini taqqoslang.

- **Boshlash joyi** [BR-STOCK-006](rules/stock.md#br-stock-006) · [BR-PREP-012](rules/prep.md#br-prep-012) · [BR-STOCK-013](rules/stock.md#br-stock-013) · [BR-HISTORY-006](rules/history.md#br-history-006)
- **Birinchi tekshiruv** [BR-STOCK-006](coverage/stock.md#br-stock-006) → [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides`:541](../../src/core/inventory_movements_inline_tests.rs#L541) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [QR](#module-qr) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PREP](#module-prep) · [WASTE](#module-waste) · [METAL](#module-metal) · [SYNC](#module-sync) · [BATCH](#module-batch)
- **Bu yerga murojaat qiladigan modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [CANCEL](#module-cancel) · [MAP](#module-map) · [MATERIAL](#module-material) · [PREP](#module-prep) · [SPLIT](#module-split) · [PADDON](#module-paddon) · [METAL](#module-metal) · [BATCH](#module-batch) · [CATALOG](#module-catalog)

## Module-TRAIN

**[O‘quv buyurtmalari](rules/train.md)** · [Kirish va DB](trace/train.md) · [Testlar](coverage/train.md)

Haqiqiy order, server training va mobil TestMode ni uchta alohida yo‘l sifatida tekshiring. Rejim o‘chgach real navbat qaytishi va eski eventlar holatini ko‘ring.

- **Boshlash joyi** [BR-TRAIN-001](rules/train.md#br-train-001) · [BR-TRAIN-004](rules/train.md#br-train-004) · [BR-TRAIN-005](rules/train.md#br-train-005) · [BR-TRAIN-007](rules/train.md#br-train-007)
- **Birinchi tekshiruv** [BR-TRAIN-005](coverage/train.md#br-train-005) → [`training_input_batch_set_uses_partial_then_full_completion`:301](../../src/http/handlers/admin/training_inline_tests.rs#L301) · o‘tgan
- **Bog‘liq modullar** [MACHINE](#module-machine) · [RUN](#module-run) · [MAP](#module-map) · [WIP](#module-wip) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [PAINT](#module-paint) · [SYNC](#module-sync)
- **Bu yerga murojaat qiladigan modullar** [PAINT](#module-paint)

## Module-PLAN

**[Hisob andozasi va birgalikdagi bosma](rules/plan.md)** · [Kirish va DB](trace/plan.md) · [Testlar](coverage/plan.md)

Andoza egasi va o‘quvchi huquqlarini rasm uchun ham solishtiring. Combo revision almashganda avval ochilgan orderdagi kadr rejasini tekshiring.

- **Boshlash joyi** [BR-PLAN-001](rules/plan.md#br-plan-001) · [BR-PLAN-004](rules/plan.md#br-plan-004) · [BR-PLAN-006](rules/plan.md#br-plan-006) · [BR-PLAN-008](rules/plan.md#br-plan-008) · [BR-MAP-006](rules/map.md#br-map-006)
- **Birinchi tekshiruv** [BR-PLAN-008](coverage/plan.md#br-plan-008) → [`combo_order_rejects_forged_primary_identity_before_hydration_without_writes`:30](../../src/http/admin_route_tests/combos.rs#L30) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [MACHINE](#module-machine) · [MAP](#module-map) · [CALC](#module-calc) · [HISTORY](#module-history) · [CUT](#module-cut) · [QOLIP](#module-qolip) · [CATALOG](#module-catalog)
- **Bu yerga murojaat qiladigan modullar** [MAP](#module-map) · [CATALOG](#module-catalog)

## Module-CATALOG

**[Mahsulot va guruh chegarasi](rules/catalog.md)** · [Kirish va DB](trace/catalog.md) · [Testlar](coverage/catalog.md)

Mahsulot yoki guruhni ko‘chirishdan oldin mijoz, tayyor mahsulot tasnifi, faol order va material doirasi qanday o‘zgarishini tekshiring.

- **Boshlash joyi** [BR-CATALOG-003](rules/catalog.md#br-catalog-003) · [BR-CATALOG-005](rules/catalog.md#br-catalog-005) · [BR-CATALOG-007](rules/catalog.md#br-catalog-007) · [BR-MAP-006](rules/map.md#br-map-006)
- **Birinchi tekshiruv** [BR-CATALOG-005](coverage/catalog.md#br-catalog-005) → [`admin_item_delete_returns_conflict_while_item_is_in_active_order`:415](../../src/http/admin_route_tests/admin_edge_cases.rs#L415) · o‘tgan
- **Bog‘liq modullar** [ACCESS](#module-access) · [MAP](#module-map) · [MATERIAL](#module-material) · [HISTORY](#module-history) · [QOLIP](#module-qolip) · [BATCH](#module-batch) · [STOCK](#module-stock) · [PLAN](#module-plan)
- **Bu yerga murojaat qiladigan modullar** [MAP](#module-map) · [PLAN](#module-plan)
