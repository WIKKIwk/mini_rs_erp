# Accord MES · qoidalar indeksi

[Audit chegarasi va yangilash](README.md) · [Holat](PROGRESS.md) · [Asosiy xavflar](risks.md) · [Qaror jadvallari](decisions.md) · [Xodim almashuvi](cross-role.md)

**29 modul · 16 rol inventari · 284 nomlangan amal · 284 qoida.** 201 VERIFIED, 70 IMPLEMENTED, 13 CONFLICT. Qoidaning to‘liq matni faqat o‘z modulida. Bir xil ID bilan kod izi va ssenariyga o‘tiladi.

## Qidirish

| Qo‘lingizdagi ma’lumot | Qayerdan boshlash |
|---|---|
| Rol yoki ruxsat | [Rollar va 52 huquq kodi](roles.md) · [Rollararo qaror](cross-role.md) |
| Amal nomi yoki Rule ID | [Nom va ID ro‘yxati](#amallar) · [Teskari amallar](states.md#rollbackni-qidirish) |
| Modul | [29 modul](#modullar) · [O‘zgarish ta’siri](dependencies.md) |
| Holat | [Queue, session, batch, WIP, lifecycle](states.md) · [Qaror jadvallari](decisions.md) |
| V2 ekran yoki route | [AppRoutes va RouteAccess](navigation.md) · [Tashqi chaqiruv](HTTP.md) |
| HTTP usuli va URL | [API dan kartaga](HTTP.md) · [Kirish doirasi](roles.md) |
| Jadval yoki ko‘rinish | [PostgreSQL, saqlash va tranzaksiyalar](database.md) |
| Fayl va symbol | [Manba fayli](SOURCES.md) · [Manba va qatlam](layers.md) |
| Test nomi yoki fayli | [Teskari test indeksi](TEST-INDEX.md) · [Qamrov va GWT](TESTS.md) · [Buyruqlar](test-runs.md) |
| Farqli natija yoki noaniq talab | [13 tafovut](inconsistencies.md) · [20 savol](open-questions.md) · [Tajribaning 24 savoli](study.md) |

## Tez kirish

- **Start va ruxsat** [BR-ACCESS-002](rules/access.md#br-access-002) · [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-RUN-001](rules/run.md#br-run-001) · [BR-MATERIAL-001](rules/material.md#br-material-001) · [BR-QOLIP-001](rules/qolip.md#br-qolip-001)
- **Pause, Resume, Re-pause** [BR-PAUSE-001](rules/pause.md#br-pause-001) · [BR-PAUSE-002](rules/pause.md#br-pause-002) · [BR-PAUSE-005](rules/pause.md#br-pause-005) · [BR-PAUSE-006](rules/pause.md#br-pause-006) · [BR-PAUSE-008](rules/pause.md#br-pause-008)
- **Temporary Pause va javob yo‘qolishi** [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-004](rules/pause.md#br-pause-004) · [BR-PAUSE-007](rules/pause.md#br-pause-007)
- **Rollback, Cancel Start va skan** [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-CANCEL-002](rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) · [BR-CANCEL-004](rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](rules/cancel.md#br-cancel-006)
- **Merge, Split, Return** [BR-RUN-005](rules/run.md#br-run-005) · [BR-SPLIT-002](rules/split.md#br-split-002) · [BR-SPLIT-005](rules/split.md#br-split-005) · [BR-WIP-006](rules/wip.md#br-wip-006) · [BR-PREP-013](rules/prep.md#br-prep-013) · [BR-QOLIP-005](rules/qolip.md#br-qolip-005) · [BR-STOCK-003](rules/stock.md#br-stock-003)
- **Finish, Reopen, Reclose** [BR-RUN-006](rules/run.md#br-run-006) · [BR-RUN-007](rules/run.md#br-run-007) · [BR-MAP-012](rules/map.md#br-map-012) · [BR-CLOSE-001](rules/close.md#br-close-001) · [BR-CLOSE-002](rules/close.md#br-close-002) · [BR-CLOSE-004](rules/close.md#br-close-004)
- **Natijasiz so‘rov va Bosma hisobini yopish** [BR-CLOSE-005](rules/close.md#br-close-005) · [BR-CLOSE-006](rules/close.md#br-close-006) · [BR-CLOSE-007](rules/close.md#br-close-007) · [BR-PAINT-002](rules/paint.md#br-paint-002)
- **Reja, navbat va freeze** [BR-MAP-001](rules/map.md#br-map-001) · [BR-MAP-003](rules/map.md#br-map-003) · [BR-MAP-004](rules/map.md#br-map-004) · [BR-MAP-005](rules/map.md#br-map-005) · [BR-MAP-010](rules/map.md#br-map-010) · [BR-MAP-011](rules/map.md#br-map-011) · [BR-MAP-017](rules/map.md#br-map-017)
- **Rezka, QR va netto** [BR-REZKA-002](rules/rezka.md#br-rezka-002) · [BR-REZKA-004](rules/rezka.md#br-rezka-004) · [BR-QR-002](rules/qr.md#br-qr-002) · [BR-QR-003](rules/qr.md#br-qr-003) · [BR-CALC-001](rules/calc.md#br-calc-001) · [BR-PADDON-009](rules/paddon.md#br-paddon-009)
- **Tayyorlov va bichim** [BR-PREP-005](rules/prep.md#br-prep-005) · [BR-PREP-014](rules/prep.md#br-prep-014) · [BR-CUT-004](rules/cut.md#br-cut-004) · [BR-CUT-006](rules/cut.md#br-cut-006) · [BR-CUT-008](rules/cut.md#br-cut-008) · [BR-FORMULA-008](rules/formula.md#br-formula-008) · [BR-HISTORY-006](rules/history.md#br-history-006)
- **Chiqindi va yakuniy qabul** [BR-WASTE-005](rules/waste.md#br-waste-005) · [BR-WASTE-008](rules/waste.md#br-waste-008) · [BR-PAINT-004](rules/paint.md#br-paint-004) · [BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011)

## Rol bo‘yicha

[`aparatchi`](roles/aparatchi.md) · [`rezka_master`](roles/rezka_master.md) · [`brigader`](roles/brigader.md) · [`admin`](roles/admin.md) · [`tayyorlov_masteri`](roles/tayyorlov_masteri.md) · [`tayyorlov_ishchisi`](roles/tayyorlov_ishchisi.md) · [`homashyo_rezkachi`](roles/homashyo_rezkachi.md) · [`qolipchi`](roles/qolipchi.md) · [`boyoqchi`](roles/boyoqchi.md) · [`material_taminotchi`](roles/material_taminotchi.md) · [`metalayzer`](roles/metalayzer.md) · [`chiqindi_qabulchi`](roles/chiqindi_qabulchi.md) · [`werka`](roles/werka.md) · [`sales_manager`](roles/sales_manager.md) · [`customer`](roles/customer.md) · [`supplier`](roles/supplier.md)

## Modullar

| Modul va qoidalar | Amallar | Soni | Tekshiruv |
|---|---|---|---|
| [Rollar va ruxsatlar](rules/access.md) | [ACCESS](#op-access) | 16 | [Iz](trace/access.md) · [Sinov](coverage/access.md) · [Ta’sir](dependencies.md#module-access) |
| [Uskuna va xodim](rules/machine.md) | [MACHINE](#op-machine) | 13 | [Iz](trace/machine.md) · [Sinov](coverage/machine.md) · [Ta’sir](dependencies.md#module-machine) |
| [Navbat va reja](rules/queue.md) | [QUEUE](#op-queue) | 8 | [Iz](trace/queue.md) · [Sinov](coverage/queue.md) · [Ta’sir](dependencies.md#module-queue) |
| [Ish sikli](rules/run.md) | [RUN](#op-run) | 8 | [Iz](trace/run.md) · [Sinov](coverage/run.md) · [Ta’sir](dependencies.md#module-run) |
| [Pauza va ijrochi almashuvi](rules/pause.md) | [PAUSE](#op-pause) | 8 | [Iz](trace/pause.md) · [Sinov](coverage/pause.md) · [Ta’sir](dependencies.md#module-pause) |
| [Start va skanni qaytarish](rules/cancel.md) | [CANCEL](#op-cancel) | 6 | [Iz](trace/cancel.md) · [Sinov](coverage/cancel.md) · [Ta’sir](dependencies.md#module-cancel) |
| [Yopish va qayta ochish](rules/close.md) | [CLOSE](#op-close) | 7 | [Iz](trace/close.md) · [Sinov](coverage/close.md) · [Ta’sir](dependencies.md#module-close) |
| [Xarita va buyurtma](rules/map.md) | [MAP](#op-map) | 17 | [Iz](trace/map.md) · [Sinov](coverage/map.md) · [Ta’sir](dependencies.md#module-map) |
| [WIP va kelib chiqish](rules/wip.md) | [WIP](#op-wip) | 6 | [Iz](trace/wip.md) · [Sinov](coverage/wip.md) · [Ta’sir](dependencies.md#module-wip) |
| [QR va chop etish](rules/qr.md) | [QR](#op-qr) | 5 | [Iz](trace/qr.md) · [Sinov](coverage/qr.md) · [Ta’sir](dependencies.md#module-qr) |
| [Rezka natijalari](rules/rezka.md) | [REZKA](#op-rezka) | 6 | [Iz](trace/rezka.md) · [Sinov](coverage/rezka.md) · [Ta’sir](dependencies.md#module-rezka) |
| [Material va sarf](rules/material.md) | [MATERIAL](#op-material) | 11 | [Iz](trace/material.md) · [Sinov](coverage/material.md) · [Ta’sir](dependencies.md#module-material) |
| [Miqdor va hisob](rules/calc.md) | [CALC](#op-calc) | 7 | [Iz](trace/calc.md) · [Sinov](coverage/calc.md) · [Ta’sir](dependencies.md#module-calc) |
| [Tarix va jurnallar](rules/history.md) | [HISTORY](#op-history) | 13 | [Iz](trace/history.md) · [Sinov](coverage/history.md) · [Ta’sir](dependencies.md#module-history) |
| [Tayyorlov ishlab chiqarishi](rules/prep.md) | [PREP](#op-prep) | 16 | [Iz](trace/prep.md) · [Sinov](coverage/prep.md) · [Ta’sir](dependencies.md#module-prep) |
| [Tayyorlov kesimi](rules/cut.md) | [CUT](#op-cut) | 12 | [Iz](trace/cut.md) · [Sinov](coverage/cut.md) · [Ta’sir](dependencies.md#module-cut) |
| [Retsept va reja](rules/formula.md) | [FORMULA](#op-formula) | 8 | [Iz](trace/formula.md) · [Sinov](coverage/formula.md) · [Ta’sir](dependencies.md#module-formula) |
| [Xomashyoni bo‘lish](rules/split.md) | [SPLIT](#op-split) | 7 | [Iz](trace/split.md) · [Sinov](coverage/split.md) · [Ta’sir](dependencies.md#module-split) |
| [Paddon va ombor chegarasi](rules/paddon.md) | [PADDON](#op-paddon) | 15 | [Iz](trace/paddon.md) · [Sinov](coverage/paddon.md) · [Ta’sir](dependencies.md#module-paddon) |
| [Qolip aylanishi](rules/qolip.md) | [QOLIP](#op-qolip) | 14 | [Iz](trace/qolip.md) · [Sinov](coverage/qolip.md) · [Ta’sir](dependencies.md#module-qolip) |
| [Chiqindi](rules/waste.md) | [WASTE](#op-waste) | 9 | [Iz](trace/waste.md) · [Sinov](coverage/waste.md) · [Ta’sir](dependencies.md#module-waste) |
| [Metalayzer](rules/metal.md) | [METAL](#op-metal) | 3 | [Iz](trace/metal.md) · [Sinov](coverage/metal.md) · [Ta’sir](dependencies.md#module-metal) |
| [Bo‘yoq qaytarish](rules/paint.md) | [PAINT](#op-paint) | 5 | [Iz](trace/paint.md) · [Sinov](coverage/paint.md) · [Ta’sir](dependencies.md#module-paint) |
| [Aloqa va sinxronlash](rules/sync.md) | [SYNC](#op-sync) | 13 | [Iz](trace/sync.md) · [Sinov](coverage/sync.md) · [Ta’sir](dependencies.md#module-sync) |
| [Tarozi, kirim va partiya](rules/batch.md) | [BATCH](#op-batch) | 8 | [Iz](trace/batch.md) · [Sinov](coverage/batch.md) · [Ta’sir](dependencies.md#module-batch) |
| [Xomashyo va inventar harakati](rules/stock.md) | [STOCK](#op-stock) | 17 | [Iz](trace/stock.md) · [Sinov](coverage/stock.md) · [Ta’sir](dependencies.md#module-stock) |
| [O‘quv buyurtmalari](rules/train.md) | [TRAIN](#op-train) | 8 | [Iz](trace/train.md) · [Sinov](coverage/train.md) · [Ta’sir](dependencies.md#module-train) |
| [Hisob andozasi va birgalikdagi bosma](rules/plan.md) | [PLAN](#op-plan) | 9 | [Iz](trace/plan.md) · [Sinov](coverage/plan.md) · [Ta’sir](dependencies.md#module-plan) |
| [Mahsulot va guruh chegarasi](rules/catalog.md) | [CATALOG](#op-catalog) | 9 | [Iz](trace/catalog.md) · [Sinov](coverage/catalog.md) · [Ta’sir](dependencies.md#module-catalog) |

## Terminal orqali izlash

ERP repo ildizidan kerakli bitta so‘rovni tanlang. Fayl nomlari, URLlar va test nomlari asl holida yozilgan.

```sh
rg -n '^## BR-PAUSE-006$' docs/business-rules/{rules,trace,coverage}
rg -n -i -F 'Re-pause' docs/business-rules/INDEX.md
rg -n -F '/production-maps/re-pause' docs/business-rules/HTTP.md
rg -n -F 'mini_order_run_sessions' docs/business-rules/database.md
rg -n -F 're_pause.rs' docs/business-rules/lookup/source-*.md
rg -n -F 'rezka_master_can_re_pause_after_resuming_an_apparatchi_run' docs/business-rules/lookup/test-*.md
```

## Amallar

ID kartani, sinov havolasi mavjud dalil va ochiq Given / When / Then misolini ochadi. Rol uchun tegishli rol sahifasidan foydalaning. Bir amal ichidagi usullar va tarmoqlar alohida sanalmadi.

### Op-ACCESS

[Rollar va ruxsatlar](rules/access.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-ACCESS-001](rules/access.md#br-access-001) | Rol huquqini aniqlash | VERIFIED | [Sinov](coverage/access.md#br-access-001) |
| [BR-ACCESS-002](rules/access.md#br-access-002) | Navbatni ochish | VERIFIED | [Sinov](coverage/access.md#br-access-002) |
| [BR-ACCESS-003](rules/access.md#br-access-003) | Brigader ish maydoni | VERIFIED | [Sinov](coverage/access.md#br-access-003) |
| [BR-ACCESS-004](rules/access.md#br-access-004) | Rezka ish maydoni | VERIFIED | [Sinov](coverage/access.md#br-access-004) |
| [BR-ACCESS-005](rules/access.md#br-access-005) | Tayyorlov ishchisi yo‘llari | VERIFIED | [Sinov](coverage/access.md#br-access-005) |
| [BR-ACCESS-006](rules/access.md#br-access-006) | Savdodan ishlab chiqarishga kirish | VERIFIED | [Sinov](coverage/access.md#br-access-006) |
| [BR-ACCESS-007](rules/access.md#br-access-007) | Rol va huquq to‘plamini saqlash | [CONFLICT 11](inconsistencies.md#c-11) | [Sinov](coverage/access.md#br-access-007) |
| [BR-ACCESS-008](rules/access.md#br-access-008) | Rol, guruh va apparatni tayinlash | VERIFIED | [Sinov](coverage/access.md#br-access-008) |
| [BR-ACCESS-009](rules/access.md#br-access-009) | Tizim xodimini ro‘yxatga olish | VERIFIED | [Sinov](coverage/access.md#br-access-009) |
| [BR-ACCESS-010](rules/access.md#br-access-010) | Aparatchi profilini saqlash | VERIFIED | [Sinov](coverage/access.md#br-access-010) |
| [BR-ACCESS-011](rules/access.md#br-access-011) | Aparatchini faol ro‘yxatdan chiqarish | VERIFIED | [Sinov](coverage/access.md#br-access-011) |
| [BR-ACCESS-012](rules/access.md#br-access-012) | Ta’minotchi va material guruhini boshqarish | VERIFIED | [Sinov](coverage/access.md#br-access-012) |
| [BR-ACCESS-013](rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish | VERIFIED | [Sinov](coverage/access.md#br-access-013) |
| [BR-ACCESS-014](rules/access.md#br-access-014) | Profil va tayinlovni yangilash | VERIFIED | [Sinov](coverage/access.md#br-access-014) |
| [BR-ACCESS-015](rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish | VERIFIED | [Sinov](coverage/access.md#br-access-015) |
| [BR-ACCESS-016](rules/access.md#br-access-016) | Hisobdan chiqish | VERIFIED | [Sinov](coverage/access.md#br-access-016) |

### Op-MACHINE

[Uskuna va xodim](rules/machine.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-MACHINE-001](rules/machine.md#br-machine-001) | Uskuna doirasini olish | VERIFIED | [Sinov](coverage/machine.md#br-machine-001) |
| [BR-MACHINE-002](rules/machine.md#br-machine-002) | Kesuvchini biriktirish | VERIFIED | [Sinov](coverage/machine.md#br-machine-002) |
| [BR-MACHINE-003](rules/machine.md#br-machine-003) | Rezka parametrlarini saqlash | VERIFIED | [Sinov](coverage/machine.md#br-machine-003) |
| [BR-MACHINE-004](rules/machine.md#br-machine-004) | Bosma tomonini tanlash | VERIFIED | [Sinov](coverage/machine.md#br-machine-004) |
| [BR-MACHINE-005](rules/machine.md#br-machine-005) | Laminatsiya yorliqlarini sozlash | VERIFIED | [Sinov](coverage/machine.md#br-machine-005) |
| [BR-MACHINE-006](rules/machine.md#br-machine-006) | Ishchi guruhini tuzish yoki qayta nomlash | VERIFIED | [Sinov](coverage/machine.md#br-machine-006) |
| [BR-MACHINE-007](rules/machine.md#br-machine-007) | Uskuna yaratish, tahrirlash va faoliyatini tugatish | VERIFIED | [Sinov](coverage/machine.md#br-machine-007) |
| [BR-MACHINE-008](rules/machine.md#br-machine-008) | Uskuna AASX faylini olish va almashtirish | IMPLEMENTED | [Sinov](coverage/machine.md#br-machine-008) |
| [BR-MACHINE-009](rules/machine.md#br-machine-009) | Apparatlar to‘plamini boshqarish | VERIFIED | [Sinov](coverage/machine.md#br-machine-009) |
| [BR-MACHINE-010](rules/machine.md#br-machine-010) | Ishlab chiqarish joyini apparatga bog‘lash | VERIFIED | [Sinov](coverage/machine.md#br-machine-010) |
| [BR-MACHINE-011](rules/machine.md#br-machine-011) | Zavod xaritasi obyektini bog‘lash | VERIFIED | [Sinov](coverage/machine.md#br-machine-011) |
| [BR-MACHINE-012](rules/machine.md#br-machine-012) | Zavod xaritasida rulonni sanash | VERIFIED | [Sinov](coverage/machine.md#br-machine-012) |
| [BR-MACHINE-013](rules/machine.md#br-machine-013) | Xaritada apparat tayyorligini ko‘rsatish | VERIFIED | [Sinov](coverage/machine.md#br-machine-013) |

### Op-QUEUE

[Navbat va reja](rules/queue.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-QUEUE-001](rules/queue.md#br-queue-001) | Navbatni yig‘ish | [CONFLICT 01](inconsistencies.md#c-01) | [Sinov](coverage/queue.md#br-queue-001) |
| [BR-QUEUE-002](rules/queue.md#br-queue-002) | Navbat ustuvorligi | VERIFIED | [Sinov](coverage/queue.md#br-queue-002) |
| [BR-QUEUE-003](rules/queue.md#br-queue-003) | Siyosatni almashtirish | VERIFIED | [Sinov](coverage/queue.md#br-queue-003) |
| [BR-QUEUE-004](rules/queue.md#br-queue-004) | Bitta o‘rinni siljitish | VERIFIED | [Sinov](coverage/queue.md#br-queue-004) |
| [BR-QUEUE-005](rules/queue.md#br-queue-005) | Butun navbatni yozish | VERIFIED | [Sinov](coverage/queue.md#br-queue-005) |
| [BR-QUEUE-006](rules/queue.md#br-queue-006) | Quvvat va tanaffus | VERIFIED | [Sinov](coverage/queue.md#br-queue-006) |
| [BR-QUEUE-007](rules/queue.md#br-queue-007) | Vaqt band qilish | VERIFIED | [Sinov](coverage/queue.md#br-queue-007) |
| [BR-QUEUE-008](rules/queue.md#br-queue-008) | Rezervatsiyani bekor qilish | VERIFIED | [Sinov](coverage/queue.md#br-queue-008) |

### Op-RUN

[Ish sikli](rules/run.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-RUN-001](rules/run.md#br-run-001) | Start | VERIFIED | [Sinov](coverage/run.md#br-run-001) |
| [BR-RUN-002](rules/run.md#br-run-002) | Rang sinovini band qilish | VERIFIED | [Sinov](coverage/run.md#br-run-002) |
| [BR-RUN-003](rules/run.md#br-run-003) | Rang sinovini yakunlash | VERIFIED | [Sinov](coverage/run.md#br-run-003) |
| [BR-RUN-004](rules/run.md#br-run-004) | Muammo bilan muzlatish | VERIFIED | [Sinov](coverage/run.md#br-run-004) |
| [BR-RUN-005](rules/run.md#br-run-005) | Merge | VERIFIED | [Sinov](coverage/run.md#br-run-005) |
| [BR-RUN-006](rules/run.md#br-run-006) | Roll Complete | VERIFIED | [Sinov](coverage/run.md#br-run-006) |
| [BR-RUN-007](rules/run.md#br-run-007) | Finish / Complete | VERIFIED | [Sinov](coverage/run.md#br-run-007) |
| [BR-RUN-008](rules/run.md#br-run-008) | Hodisani takrorlash | VERIFIED | [Sinov](coverage/run.md#br-run-008) |

### Op-PAUSE

[Pauza va ijrochi almashuvi](rules/pause.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-PAUSE-001](rules/pause.md#br-pause-001) | Oddiy Pause | VERIFIED | [Sinov](coverage/pause.md#br-pause-001) |
| [BR-PAUSE-002](rules/pause.md#br-pause-002) | Resume | VERIFIED | [Sinov](coverage/pause.md#br-pause-002) |
| [BR-PAUSE-003](rules/pause.md#br-pause-003) | Temporary Pause | VERIFIED | [Sinov](coverage/pause.md#br-pause-003) |
| [BR-PAUSE-004](rules/pause.md#br-pause-004) | Temporary Resume | VERIFIED | [Sinov](coverage/pause.md#br-pause-004) |
| [BR-PAUSE-005](rules/pause.md#br-pause-005) | Re-pause imkonini berish | VERIFIED | [Sinov](coverage/pause.md#br-pause-005) |
| [BR-PAUSE-006](rules/pause.md#br-pause-006) | Re-pause bajarish | VERIFIED | [Sinov](coverage/pause.md#br-pause-006) |
| [BR-PAUSE-007](rules/pause.md#br-pause-007) | Vaqtinchalik pauza javobini qabul qilish | VERIFIED | [Sinov](coverage/pause.md#br-pause-007) |
| [BR-PAUSE-008](rules/pause.md#br-pause-008) | Rulonni yechish va smena | VERIFIED | [Sinov](coverage/pause.md#br-pause-008) |

### Op-CANCEL

[Start va skanni qaytarish](rules/cancel.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-CANCEL-001](rules/cancel.md#br-cancel-001) | Cancel Start | [CONFLICT 12](inconsistencies.md#c-12) | [Sinov](coverage/cancel.md#br-cancel-001) |
| [BR-CANCEL-002](rules/cancel.md#br-cancel-002) | Checkpoint solishtirish | IMPLEMENTED | [Sinov](coverage/cancel.md#br-cancel-002) |
| [BR-CANCEL-003](rules/cancel.md#br-cancel-003) | Resursni tiklash | IMPLEMENTED | [Sinov](coverage/cancel.md#br-cancel-003) |
| [BR-CANCEL-004](rules/cancel.md#br-cancel-004) | Skan tarixini o‘qish | IMPLEMENTED | [Sinov](coverage/cancel.md#br-cancel-004) |
| [BR-CANCEL-005](rules/cancel.md#br-cancel-005) | Bitta rulonni qaytarish | IMPLEMENTED | [Sinov](coverage/cancel.md#br-cancel-005) |
| [BR-CANCEL-006](rules/cancel.md#br-cancel-006) | Oxirgi skanni qaytarish | IMPLEMENTED | [Sinov](coverage/cancel.md#br-cancel-006) |

### Op-CLOSE

[Yopish va qayta ochish](rules/close.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-CLOSE-001](rules/close.md#br-close-001) | Reopen preview | IMPLEMENTED | [Sinov](coverage/close.md#br-close-001) |
| [BR-CLOSE-002](rules/close.md#br-close-002) | Reopen | IMPLEMENTED | [Sinov](coverage/close.md#br-close-002) |
| [BR-CLOSE-003](rules/close.md#br-close-003) | Reopen manbalarini ajratish | IMPLEMENTED | [Sinov](coverage/close.md#br-close-003) |
| [BR-CLOSE-004](rules/close.md#br-close-004) | Reclose | IMPLEMENTED | [Sinov](coverage/close.md#br-close-004) |
| [BR-CLOSE-005](rules/close.md#br-close-005) | Natijasiz yopish so‘rovi | VERIFIED | [Sinov](coverage/close.md#br-close-005) |
| [BR-CLOSE-006](rules/close.md#br-close-006) | Yopish qarori | VERIFIED | [Sinov](coverage/close.md#br-close-006) |
| [BR-CLOSE-007](rules/close.md#br-close-007) | Bosmada yechilgan rulon hisobini yopish | VERIFIED | [Sinov](coverage/close.md#br-close-007) |

### Op-MAP

[Xarita va buyurtma](rules/map.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-MAP-001](rules/map.md#br-map-001) | Xarita saqlash | VERIFIED | [Sinov](coverage/map.md#br-map-001) |
| [BR-MAP-002](rules/map.md#br-map-002) | Buyurtmani tahrirlash | VERIFIED | [Sinov](coverage/map.md#br-map-002) |
| [BR-MAP-003](rules/map.md#br-map-003) | Freeze so‘rovi | VERIFIED | [Sinov](coverage/map.md#br-map-003) |
| [BR-MAP-004](rules/map.md#br-map-004) | Freeze ni bekor qilish va Unfreeze | VERIFIED | [Sinov](coverage/map.md#br-map-004) |
| [BR-MAP-005](rules/map.md#br-map-005) | Muddatidan avval yopish | VERIFIED | [Sinov](coverage/map.md#br-map-005) |
| [BR-MAP-006](rules/map.md#br-map-006) | Buyurtma ochish | [CONFLICT 02](inconsistencies.md#c-02) | [Sinov](coverage/map.md#br-map-006) |
| [BR-MAP-007](rules/map.md#br-map-007) | Kutilayotgan buyurtmani ochish | VERIFIED | [Sinov](coverage/map.md#br-map-007) |
| [BR-MAP-008](rules/map.md#br-map-008) | Hujjat raqami | IMPLEMENTED | [Sinov](coverage/map.md#br-map-008) |
| [BR-MAP-009](rules/map.md#br-map-009) | Xaritani hisoblab ko‘rish | VERIFIED | [Sinov](coverage/map.md#br-map-009) |
| [BR-MAP-010](rules/map.md#br-map-010) | Pending Move | VERIFIED | [Sinov](coverage/map.md#br-map-010) |
| [BR-MAP-011](rules/map.md#br-map-011) | Apparatus Transfer | VERIFIED | [Sinov](coverage/map.md#br-map-011) |
| [BR-MAP-012](rules/map.md#br-map-012) | Stage yakuni | VERIFIED | [Sinov](coverage/map.md#br-map-012) |
| [BR-MAP-013](rules/map.md#br-map-013) | Barcha buyurtmalarni favqulodda tozalash | IMPLEMENTED | [Sinov](coverage/map.md#br-map-013) |
| [BR-MAP-014](rules/map.md#br-map-014) | Telegramdan pending qabul qilish | VERIFIED | [Sinov](coverage/map.md#br-map-014) |
| [BR-MAP-015](rules/map.md#br-map-015) | Pendingdan avtomatik xarita ochish | IMPLEMENTED | [Sinov](coverage/map.md#br-map-015) |
| [BR-MAP-016](rules/map.md#br-map-016) | Buyurtmani tashqi jadvalga chiqarish | VERIFIED | [Sinov](coverage/map.md#br-map-016) |
| [BR-MAP-017](rules/map.md#br-map-017) | Buyurtmani o‘chirish | [CONFLICT 10](inconsistencies.md#c-10) | [Sinov](coverage/map.md#br-map-017) |

### Op-WIP

[WIP va kelib chiqish](rules/wip.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-WIP-001](rules/wip.md#br-wip-001) | WIP yo‘lini aniqlash | VERIFIED | [Sinov](coverage/wip.md#br-wip-001) |
| [BR-WIP-002](rules/wip.md#br-wip-002) | Opening WIP kiritish | VERIFIED | [Sinov](coverage/wip.md#br-wip-002) |
| [BR-WIP-003](rules/wip.md#br-wip-003) | Opening kirimini topish | VERIFIED | [Sinov](coverage/wip.md#br-wip-003) |
| [BR-WIP-004](rules/wip.md#br-wip-004) | Opening WIP bekor qilish | VERIFIED | [Sinov](coverage/wip.md#br-wip-004) |
| [BR-WIP-005](rules/wip.md#br-wip-005) | WIP ro‘yxati | VERIFIED | [Sinov](coverage/wip.md#br-wip-005) |
| [BR-WIP-006](rules/wip.md#br-wip-006) | Qatlam qoldig‘ini qaytarish | VERIFIED | [Sinov](coverage/wip.md#br-wip-006) |

### Op-QR

[QR va chop etish](rules/qr.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-QR-001](rules/qr.md#br-qr-001) | QR lookup | VERIFIED | [Sinov](coverage/qr.md#br-qr-001) |
| [BR-QR-002](rules/qr.md#br-qr-002) | QR pasporti | VERIFIED | [Sinov](coverage/qr.md#br-qr-002) |
| [BR-QR-003](rules/qr.md#br-qr-003) | Rulon qiymatini tuzatish | VERIFIED | [Sinov](coverage/qr.md#br-qr-003) |
| [BR-QR-004](rules/qr.md#br-qr-004) | QR qayta chop etish | IMPLEMENTED | [Sinov](coverage/qr.md#br-qr-004) |
| [BR-QR-005](rules/qr.md#br-qr-005) | Skan uchun boshlang‘ich ma’lumot | VERIFIED | [Sinov](coverage/qr.md#br-qr-005) |

### Op-REZKA

[Rezka natijalari](rules/rezka.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-REZKA-001](rules/rezka.md#br-rezka-001) | Rezka kartasini tiklash | VERIFIED | [Sinov](coverage/rezka.md#br-rezka-001) |
| [BR-REZKA-002](rules/rezka.md#br-rezka-002) | Kadr yozish | VERIFIED | [Sinov](coverage/rezka.md#br-rezka-002) |
| [BR-REZKA-003](rules/rezka.md#br-rezka-003) | Og‘ish ogohlantirishi | VERIFIED | [Sinov](coverage/rezka.md#br-rezka-003) |
| [BR-REZKA-004](rules/rezka.md#br-rezka-004) | Rezka chiqindisini yakunlash | VERIFIED | [Sinov](coverage/rezka.md#br-rezka-004) |
| [BR-REZKA-005](rules/rezka.md#br-rezka-005) | Rezka astatka | VERIFIED | [Sinov](coverage/rezka.md#br-rezka-005) |
| [BR-REZKA-006](rules/rezka.md#br-rezka-006) | Astatka takrorini solishtirish | [CONFLICT 07](inconsistencies.md#c-07) | [Sinov](coverage/rezka.md#br-rezka-006) |

### Op-MATERIAL

[Material va sarf](rules/material.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-MATERIAL-001](rules/material.md#br-material-001) | Start materialini tekshirish | VERIFIED | [Sinov](coverage/material.md#br-material-001) |
| [BR-MATERIAL-002](rules/material.md#br-material-002) | Material bog‘lash | VERIFIED | [Sinov](coverage/material.md#br-material-002) |
| [BR-MATERIAL-003](rules/material.md#br-material-003) | Rulon eni | VERIFIED | [Sinov](coverage/material.md#br-material-003) |
| [BR-MATERIAL-004](rules/material.md#br-material-004) | Yetkazishni qabul qilish | VERIFIED | [Sinov](coverage/material.md#br-material-004) |
| [BR-MATERIAL-005](rules/material.md#br-material-005) | Ish vaqtida kirim | VERIFIED | [Sinov](coverage/material.md#br-material-005) |
| [BR-MATERIAL-006](rules/material.md#br-material-006) | Bog‘lash so‘rovi | VERIFIED | [Sinov](coverage/material.md#br-material-006) |
| [BR-MATERIAL-007](rules/material.md#br-material-007) | Ishchi materialni o‘zi tanlashi | IMPLEMENTED | [Sinov](coverage/material.md#br-material-007) |
| [BR-MATERIAL-008](rules/material.md#br-material-008) | Qatlam hisoblagichi | IMPLEMENTED | [Sinov](coverage/material.md#br-material-008) |
| [BR-MATERIAL-009](rules/material.md#br-material-009) | Apparatning material talabini o‘zgartirish | VERIFIED | [Sinov](coverage/material.md#br-material-009) |
| [BR-MATERIAL-010](rules/material.md#br-material-010) | Material balansi | VERIFIED | [Sinov](coverage/material.md#br-material-010) |
| [BR-MATERIAL-011](rules/material.md#br-material-011) | Materialni orderdan uzish | [CONFLICT 13](inconsistencies.md#c-13) | [Sinov](coverage/material.md#br-material-011) |

### Op-CALC

[Miqdor va hisob](rules/calc.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-CALC-001](rules/calc.md#br-calc-001) | Rulon netto va qoldiq | VERIFIED | [Sinov](coverage/calc.md#br-calc-001) |
| [BR-CALC-002](rules/calc.md#br-calc-002) | Buyurtma metrajini hisoblash | VERIFIED | [Sinov](coverage/calc.md#br-calc-002) |
| [BR-CALC-003](rules/calc.md#br-calc-003) | Qatlam variantini tanlash | VERIFIED | [Sinov](coverage/calc.md#br-calc-003) |
| [BR-CALC-004](rules/calc.md#br-calc-004) | V2 andozani topish | VERIFIED | [Sinov](coverage/calc.md#br-calc-004) |
| [BR-CALC-005](rules/calc.md#br-calc-005) | Yakun metrikalarini tekshirish | VERIFIED | [Sinov](coverage/calc.md#br-calc-005) |
| [BR-CALC-006](rules/calc.md#br-calc-006) | Hisob materiali va variantini saqlash | VERIFIED | [Sinov](coverage/calc.md#br-calc-006) |
| [BR-CALC-007](rules/calc.md#br-calc-007) | Hisob materiallarini tartiblash | VERIFIED | [Sinov](coverage/calc.md#br-calc-007) |

### Op-HISTORY

[Tarix va jurnallar](rules/history.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-HISTORY-001](rules/history.md#br-history-001) | Kunlik ish tarixi | VERIFIED | [Sinov](coverage/history.md#br-history-001) |
| [BR-HISTORY-002](rules/history.md#br-history-002) | Output statistikasi | VERIFIED | [Sinov](coverage/history.md#br-history-002) |
| [BR-HISTORY-003](rules/history.md#br-history-003) | Bosqich ishtirokchilari | VERIFIED | [Sinov](coverage/history.md#br-history-003) |
| [BR-HISTORY-004](rules/history.md#br-history-004) | Jarayon auditi | VERIFIED | [Sinov](coverage/history.md#br-history-004) |
| [BR-HISTORY-005](rules/history.md#br-history-005) | Tayyorlov jurnalini guruhlash | IMPLEMENTED | [Sinov](coverage/history.md#br-history-005) |
| [BR-HISTORY-006](rules/history.md#br-history-006) | Tarixiy netto | IMPLEMENTED | [Sinov](coverage/history.md#br-history-006) |
| [BR-HISTORY-007](rules/history.md#br-history-007) | Jurnal izohlarini yozish | IMPLEMENTED | [Sinov](coverage/history.md#br-history-007) |
| [BR-HISTORY-008](rules/history.md#br-history-008) | Skan izohini ko‘rsatish | VERIFIED | [Sinov](coverage/history.md#br-history-008) |
| [BR-HISTORY-009](rules/history.md#br-history-009) | Bosma astatka | VERIFIED | [Sinov](coverage/history.md#br-history-009) |
| [BR-HISTORY-010](rules/history.md#br-history-010) | Laminatsiya bo‘yicha oddiy astatka | VERIFIED | [Sinov](coverage/history.md#br-history-010) |
| [BR-HISTORY-011](rules/history.md#br-history-011) | Laminatsiya smenasini topshirish | IMPLEMENTED | [Sinov](coverage/history.md#br-history-011) |
| [BR-HISTORY-012](rules/history.md#br-history-012) | Bajarilgan ishlar va yopilgan orderlarni o‘qish | VERIFIED | [Sinov](coverage/history.md#br-history-012) |
| [BR-HISTORY-013](rules/history.md#br-history-013) | Buyurtma fotosini olish | VERIFIED | [Sinov](coverage/history.md#br-history-013) |

### Op-PREP

[Tayyorlov ishlab chiqarishi](rules/prep.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-PREP-001](rules/prep.md#br-prep-001) | Material mas’ulini tayinlash va yechish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-001) |
| [BR-PREP-002](rules/prep.md#br-prep-002) | Tayyorlov buyurtmasini tanlash | VERIFIED | [Sinov](coverage/prep.md#br-prep-002) |
| [BR-PREP-003](rules/prep.md#br-prep-003) | Apparat sozlamasini saqlash | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-003) |
| [BR-PREP-004](rules/prep.md#br-prep-004) | Ishchi ochish va tahrirlash | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-004) |
| [BR-PREP-005](rules/prep.md#br-prep-005) | Ishchi loginini boshqarish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-005) |
| [BR-PREP-006](rules/prep.md#br-prep-006) | Ishchini kesimga o‘tkazish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-006) |
| [BR-PREP-007](rules/prep.md#br-prep-007) | Jamoa ishchisi va masterini almashtirish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-007) |
| [BR-PREP-008](rules/prep.md#br-prep-008) | Seriyo ochish, nomlash va o‘chirish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-008) |
| [BR-PREP-009](rules/prep.md#br-prep-009) | Material omborlarini tanlash | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-009) |
| [BR-PREP-010](rules/prep.md#br-prep-010) | Ichki omborni boshqarish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-010) |
| [BR-PREP-011](rules/prep.md#br-prep-011) | Kirim va GScale oddiy kirimi | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-011) |
| [BR-PREP-012](rules/prep.md#br-prep-012) | Transferni tayyorlovga qabul qilish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-012) |
| [BR-PREP-013](rules/prep.md#br-prep-013) | Kirimni qaytarish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-013) |
| [BR-PREP-014](rules/prep.md#br-prep-014) | Tayyorlov sarfini ajratish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-014) |
| [BR-PREP-015](rules/prep.md#br-prep-015) | Tayyorlov so‘rovini tiklash | VERIFIED | [Sinov](coverage/prep.md#br-prep-015) |
| [BR-PREP-016](rules/prep.md#br-prep-016) | Tayyorlov zaxirasi va harakatlarini ko‘rish | IMPLEMENTED | [Sinov](coverage/prep.md#br-prep-016) |

### Op-CUT

[Tayyorlov kesimi](rules/cut.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-CUT-001](rules/cut.md#br-cut-001) | Bichim topshirish | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-001) |
| [BR-CUT-002](rules/cut.md#br-cut-002) | Bichim va Seriyoni tahrirlash | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-002) |
| [BR-CUT-003](rules/cut.md#br-cut-003) | Bichim navbatini siljitish | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-003) |
| [BR-CUT-004](rules/cut.md#br-cut-004) | Bichim Start va Resume | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-004) |
| [BR-CUT-005](rules/cut.md#br-cut-005) | Bichim Pause va astatka | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-005) |
| [BR-CUT-006](rules/cut.md#br-cut-006) | Rulonni ajratish va bichimni tugatish | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-006) |
| [BR-CUT-007](rules/cut.md#br-cut-007) | Bichimni muzlatish, erta yopish yoki bekor qilish | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-007) |
| [BR-CUT-008](rules/cut.md#br-cut-008) | Bichim natijasini kirim qilish | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-008) |
| [BR-CUT-009](rules/cut.md#br-cut-009) | Bichim yorlig‘ini chop etish | VERIFIED | [Sinov](coverage/cut.md#br-cut-009) |
| [BR-CUT-010](rules/cut.md#br-cut-010) | Eski rulon uchun Rezka sxemasi | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-010) |
| [BR-CUT-011](rules/cut.md#br-cut-011) | Bichim tarixi va kunlik ish | IMPLEMENTED | [Sinov](coverage/cut.md#br-cut-011) |
| [BR-CUT-012](rules/cut.md#br-cut-012) | Kadr va variant rejasini tanlash | VERIFIED | [Sinov](coverage/cut.md#br-cut-012) |

### Op-FORMULA

[Retsept va reja](rules/formula.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-FORMULA-001](rules/formula.md#br-formula-001) | Retsept kutubxonasi va buyurtma doirasi | IMPLEMENTED | [Sinov](coverage/formula.md#br-formula-001) |
| [BR-FORMULA-002](rules/formula.md#br-formula-002) | Shnek tarkibini yozish va o‘chirish | VERIFIED | [Sinov](coverage/formula.md#br-formula-002) |
| [BR-FORMULA-003](rules/formula.md#br-formula-003) | Komplekt va variantni nomlash | IMPLEMENTED | [Sinov](coverage/formula.md#br-formula-003) |
| [BR-FORMULA-004](rules/formula.md#br-formula-004) | Variantni tanlash va orderdan olib tashlash | IMPLEMENTED | [Sinov](coverage/formula.md#br-formula-004) |
| [BR-FORMULA-005](rules/formula.md#br-formula-005) | Shnek ulushi va qo‘shimchalarni taqsimlash | IMPLEMENTED | [Sinov](coverage/formula.md#br-formula-005) |
| [BR-FORMULA-006](rules/formula.md#br-formula-006) | Boshqa retseptdan foydalanish | IMPLEMENTED | [Sinov](coverage/formula.md#br-formula-006) |
| [BR-FORMULA-007](rules/formula.md#br-formula-007) | Retseptning hisobiy kg qiymatini ko‘rsatish | VERIFIED | [Sinov](coverage/formula.md#br-formula-007) |
| [BR-FORMULA-008](rules/formula.md#br-formula-008) | Rulon retseptini tarixga bog‘lash | IMPLEMENTED | [Sinov](coverage/formula.md#br-formula-008) |

### Op-SPLIT

[Xomashyoni bo‘lish](rules/split.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-SPLIT-001](rules/split.md#br-split-001) | Bo‘linadigan rulonni skanerlash | IMPLEMENTED | [Sinov](coverage/split.md#br-split-001) |
| [BR-SPLIT-002](rules/split.md#br-split-002) | Oddiy rulonni bo‘lish | VERIFIED | [Sinov](coverage/split.md#br-split-002) |
| [BR-SPLIT-003](rules/split.md#br-split-003) | Katta va kichik Rezka yo‘li | VERIFIED | [Sinov](coverage/split.md#br-split-003) |
| [BR-SPLIT-004](rules/split.md#br-split-004) | Vazn tafovutini qayd qilish va qo‘llash | VERIFIED | [Sinov](coverage/split.md#br-split-004) |
| [BR-SPLIT-005](rules/split.md#br-split-005) | Bo‘lishni saqlash va qayta yuborish | IMPLEMENTED | [Sinov](coverage/split.md#br-split-005) |
| [BR-SPLIT-006](rules/split.md#br-split-006) | Bola rulon yorlig‘ini qayta olish | VERIFIED | [Sinov](coverage/split.md#br-split-006) |
| [BR-SPLIT-007](rules/split.md#br-split-007) | Eski Rezka Repack | [CONFLICT 09](inconsistencies.md#c-09) | [Sinov](coverage/split.md#br-split-007) |

### Op-PADDON

[Paddon va ombor chegarasi](rules/paddon.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-PADDON-001](rules/paddon.md#br-paddon-001) | Ishlab chiqarish paddoni va ko‘rinish | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-001) |
| [BR-PADDON-002](rules/paddon.md#br-paddon-002) | Paddon boshqaruv sozlamasi | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-002) |
| [BR-PADDON-003](rules/paddon.md#br-paddon-003) | Faol paddonni tanlash va natijaga qo‘llash | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-003) |
| [BR-PADDON-004](rules/paddon.md#br-paddon-004) | WIP qo‘shish va yechish | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-004) |
| [BR-PADDON-005](rules/paddon.md#br-paddon-005) | Paddonlar o‘rtasida ko‘chirish | IMPLEMENTED | [Sinov](coverage/paddon.md#br-paddon-005) |
| [BR-PADDON-006](rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-006) |
| [BR-PADDON-007](rules/paddon.md#br-paddon-007) | Muhrdan so‘ng navbatdagi paddon | IMPLEMENTED | [Sinov](coverage/paddon.md#br-paddon-007) |
| [BR-PADDON-008](rules/paddon.md#br-paddon-008) | Paddon muhrini ochish | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-008) |
| [BR-PADDON-009](rules/paddon.md#br-paddon-009) | Paddon vaznini hisoblash | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-009) |
| [BR-PADDON-010](rules/paddon.md#br-paddon-010) | Paddonni omborga qabul qilish | VERIFIED | [Sinov](coverage/paddon.md#br-paddon-010) |
| [BR-PADDON-011](rules/paddon.md#br-paddon-011) | Bitta tayyor WIPni qabul qilish | [CONFLICT 08](inconsistencies.md#c-08) | [Sinov](coverage/paddon.md#br-paddon-011) |
| [BR-PADDON-012](rules/paddon.md#br-paddon-012) | Xomashyo paddoni kirimi | IMPLEMENTED | [Sinov](coverage/paddon.md#br-paddon-012) |
| [BR-PADDON-013](rules/paddon.md#br-paddon-013) | Rulonlarni xomashyo paddoniga biriktirish | IMPLEMENTED | [Sinov](coverage/paddon.md#br-paddon-013) |
| [BR-PADDON-014](rules/paddon.md#br-paddon-014) | Paddondan to‘liq va qisman chiqim | IMPLEMENTED | [Sinov](coverage/paddon.md#br-paddon-014) |
| [BR-PADDON-015](rules/paddon.md#br-paddon-015) | Paddon chiqimi yorlig‘ini belgilash | IMPLEMENTED | [Sinov](coverage/paddon.md#br-paddon-015) |

### Op-QOLIP

[Qolip aylanishi](rules/qolip.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-QOLIP-001](rules/qolip.md#br-qolip-001) | Bosma uchun qolipni tekshirish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-001) |
| [BR-QOLIP-002](rules/qolip.md#br-qolip-002) | Avtomatik qolipni tasdiqlash | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-002) |
| [BR-QOLIP-003](rules/qolip.md#br-qolip-003) | Resume da qolipni qayta olish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-003) |
| [BR-QOLIP-004](rules/qolip.md#br-qolip-004) | Qolipni ishchiga berish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-004) |
| [BR-QOLIP-005](rules/qolip.md#br-qolip-005) | Qolipni joyga qaytarish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-005) |
| [BR-QOLIP-006](rules/qolip.md#br-qolip-006) | Blok va katakni boshqarish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-006) |
| [BR-QOLIP-007](rules/qolip.md#br-qolip-007) | Katak va qolip QR | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-007) |
| [BR-QOLIP-008](rules/qolip.md#br-qolip-008) | Mahsulot va qolip katalogi | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-008) |
| [BR-QOLIP-009](rules/qolip.md#br-qolip-009) | To‘plamni tuzish, nomlash va ulashish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-009) |
| [BR-QOLIP-010](rules/qolip.md#br-qolip-010) | Qolipni boshqa mahsulotga o‘tkazish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-010) |
| [BR-QOLIP-011](rules/qolip.md#br-qolip-011) | Qayta ishlashga yuborish va qaytarish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-011) |
| [BR-QOLIP-012](rules/qolip.md#br-qolip-012) | Qolip paddoni va arxiv | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-012) |
| [BR-QOLIP-013](rules/qolip.md#br-qolip-013) | Qolipga tegishli ma’lumot va fayl | IMPLEMENTED | [Sinov](coverage/qolip.md#br-qolip-013) |
| [BR-QOLIP-014](rules/qolip.md#br-qolip-014) | Qolip metrajini yuritish | VERIFIED | [Sinov](coverage/qolip.md#br-qolip-014) |

### Op-WASTE

[Chiqindi](rules/waste.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-WASTE-001](rules/waste.md#br-waste-001) | Kunlik chiqindini o‘qish | [CONFLICT 04](inconsistencies.md#c-04) | [Sinov](coverage/waste.md#br-waste-001) |
| [BR-WASTE-002](rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish | [CONFLICT 05](inconsistencies.md#c-05) | [Sinov](coverage/waste.md#br-waste-002) |
| [BR-WASTE-003](rules/waste.md#br-waste-003) | Quti ochish va sozlash | VERIFIED | [Sinov](coverage/waste.md#br-waste-003) |
| [BR-WASTE-004](rules/waste.md#br-waste-004) | Qutini uskunaga bog‘lash | IMPLEMENTED | [Sinov](coverage/waste.md#br-waste-004) |
| [BR-WASTE-005](rules/waste.md#br-waste-005) | Hisobotdan chiqindi yozish | VERIFIED | [Sinov](coverage/waste.md#br-waste-005) |
| [BR-WASTE-006](rules/waste.md#br-waste-006) | Chiqindini siklga qo‘shish | IMPLEMENTED | [Sinov](coverage/waste.md#br-waste-006) |
| [BR-WASTE-007](rules/waste.md#br-waste-007) | Qutini topshirish va almashtirish | IMPLEMENTED | [Sinov](coverage/waste.md#br-waste-007) |
| [BR-WASTE-008](rules/waste.md#br-waste-008) | Chiqindi qabul qilish | IMPLEMENTED | [Sinov](coverage/waste.md#br-waste-008) |
| [BR-WASTE-009](rules/waste.md#br-waste-009) | Eski kirimga ombor tanlash va qutini bo‘shatish | IMPLEMENTED | [Sinov](coverage/waste.md#br-waste-009) |

### Op-METAL

[Metalayzer](rules/metal.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-METAL-001](rules/metal.md#br-metal-001) | Metalayzer materialini skanerlash | VERIFIED | [Sinov](coverage/metal.md#br-metal-001) |
| [BR-METAL-002](rules/metal.md#br-metal-002) | Metallashni tasdiqlash | VERIFIED | [Sinov](coverage/metal.md#br-metal-002) |
| [BR-METAL-003](rules/metal.md#br-metal-003) | Metallanganlar tarixini varaqlash | VERIFIED | [Sinov](coverage/metal.md#br-metal-003) |

### Op-PAINT

[Bo‘yoq qaytarish](rules/paint.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-PAINT-001](rules/paint.md#br-paint-001) | Qaytarilgan bo‘yoq so‘rovini berish | VERIFIED | [Sinov](coverage/paint.md#br-paint-001) |
| [BR-PAINT-002](rules/paint.md#br-paint-002) | Bo‘yoq va spirt sarfini hisoblash | VERIFIED | [Sinov](coverage/paint.md#br-paint-002) |
| [BR-PAINT-003](rules/paint.md#br-paint-003) | Rasm yuklash, olish va o‘chirish | VERIFIED | [Sinov](coverage/paint.md#br-paint-003) |
| [BR-PAINT-004](rules/paint.md#br-paint-004) | Bo‘yoqchi hisobotni yakunlashi | VERIFIED | [Sinov](coverage/paint.md#br-paint-004) |
| [BR-PAINT-005](rules/paint.md#br-paint-005) | Bo‘yoq qoralamasini tiklash | VERIFIED | [Sinov](coverage/paint.md#br-paint-005) |

### Op-SYNC

[Aloqa va sinxronlash](rules/sync.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-SYNC-001](rules/sync.md#br-sync-001) | Ishchi navbatidan sahifa olish | VERIFIED | [Sinov](coverage/sync.md#br-sync-001) |
| [BR-SYNC-002](rules/sync.md#br-sync-002) | Ishchi uchun bitta orderni ochish | [CONFLICT 03](inconsistencies.md#c-03) | [Sinov](coverage/sync.md#br-sync-002) |
| [BR-SYNC-003](rules/sync.md#br-sync-003) | Jonli kanalga kirish | [CONFLICT 06](inconsistencies.md#c-06) | [Sinov](coverage/sync.md#br-sync-003) |
| [BR-SYNC-004](rules/sync.md#br-sync-004) | Jonli o‘zgarishlarni tiklash | VERIFIED | [Sinov](coverage/sync.md#br-sync-004) |
| [BR-SYNC-005](rules/sync.md#br-sync-005) | Navbat hodisalarini qayta olish | IMPLEMENTED | [Sinov](coverage/sync.md#br-sync-005) |
| [BR-SYNC-006](rules/sync.md#br-sync-006) | Commitdan so‘ng navbatni yangilash | VERIFIED | [Sinov](coverage/sync.md#br-sync-006) |
| [BR-SYNC-007](rules/sync.md#br-sync-007) | Ta’minot vazifalarini ajratish | VERIFIED | [Sinov](coverage/sync.md#br-sync-007) |
| [BR-SYNC-008](rules/sync.md#br-sync-008) | Material yoki qolip uchun signal berish | VERIFIED | [Sinov](coverage/sync.md#br-sync-008) |
| [BR-SYNC-009](rules/sync.md#br-sync-009) | Tayyorlov jurnalini yangilash | VERIFIED | [Sinov](coverage/sync.md#br-sync-009) |
| [BR-SYNC-010](rules/sync.md#br-sync-010) | Buyurtma sahifasini o‘qish | VERIFIED | [Sinov](coverage/sync.md#br-sync-010) |
| [BR-SYNC-011](rules/sync.md#br-sync-011) | Navbat kartasi holatini tanlash | VERIFIED | [Sinov](coverage/sync.md#br-sync-011) |
| [BR-SYNC-012](rules/sync.md#br-sync-012) | Bitta buyurtma tafsilotini olish | VERIFIED | [Sinov](coverage/sync.md#br-sync-012) |
| [BR-SYNC-013](rules/sync.md#br-sync-013) | Sahifani saqlash va tiklash | VERIFIED | [Sinov](coverage/sync.md#br-sync-013) |

### Op-BATCH

[Tarozi, kirim va partiya](rules/batch.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-BATCH-001](rules/batch.md#br-batch-001) | GScale material vazifalari va katalogi | VERIFIED | [Sinov](coverage/batch.md#br-batch-001) |
| [BR-BATCH-002](rules/batch.md#br-batch-002) | RPS partiya ochish | VERIFIED | [Sinov](coverage/batch.md#br-batch-002) |
| [BR-BATCH-003](rules/batch.md#br-batch-003) | Partiya parametrlarini yangilash | VERIFIED | [Sinov](coverage/batch.md#br-batch-003) |
| [BR-BATCH-004](rules/batch.md#br-batch-004) | Partiyadan drayver orqali chop etish | VERIFIED | [Sinov](coverage/batch.md#br-batch-004) |
| [BR-BATCH-005](rules/batch.md#br-batch-005) | Mijoz printerini tasdiqlash | VERIFIED | [Sinov](coverage/batch.md#br-batch-005) |
| [BR-BATCH-006](rules/batch.md#br-batch-006) | Partiyani yopish va tarixni ko‘rish | VERIFIED | [Sinov](coverage/batch.md#br-batch-006) |
| [BR-BATCH-007](rules/batch.md#br-batch-007) | Partiyasiz QR kirimi | VERIFIED | [Sinov](coverage/batch.md#br-batch-007) |
| [BR-BATCH-008](rules/batch.md#br-batch-008) | Avtomatik tarozi chopi | VERIFIED | [Sinov](coverage/batch.md#br-batch-008) |

### Op-STOCK

[Xomashyo va inventar harakati](rules/stock.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-STOCK-001](rules/stock.md#br-stock-001) | Inventar va joylarni o‘qish | VERIFIED | [Sinov](coverage/stock.md#br-stock-001) |
| [BR-STOCK-002](rules/stock.md#br-stock-002) | Aktivni joylashtirish | VERIFIED | [Sinov](coverage/stock.md#br-stock-002) |
| [BR-STOCK-003](rules/stock.md#br-stock-003) | Aktivlarni omborga qaytarish | VERIFIED | [Sinov](coverage/stock.md#br-stock-003) |
| [BR-STOCK-004](rules/stock.md#br-stock-004) | Omborlararo transfer so‘rash | VERIFIED | [Sinov](coverage/stock.md#br-stock-004) |
| [BR-STOCK-005](rules/stock.md#br-stock-005) | Ichki transfer | VERIFIED | [Sinov](coverage/stock.md#br-stock-005) |
| [BR-STOCK-006](rules/stock.md#br-stock-006) | Transferni tasdiqlash, jo‘natish va olish | VERIFIED | [Sinov](coverage/stock.md#br-stock-006) |
| [BR-STOCK-007](rules/stock.md#br-stock-007) | Transferni rad etish yoki bekor qilish | VERIFIED | [Sinov](coverage/stock.md#br-stock-007) |
| [BR-STOCK-008](rules/stock.md#br-stock-008) | Inventar va ombor o‘zgarishlarini kuzatish | VERIFIED | [Sinov](coverage/stock.md#br-stock-008) |
| [BR-STOCK-009](rules/stock.md#br-stock-009) | Ombor va rulon ro‘yxati | VERIFIED | [Sinov](coverage/stock.md#br-stock-009) |
| [BR-STOCK-010](rules/stock.md#br-stock-010) | Omborni ochish va o‘chirish | VERIFIED | [Sinov](coverage/stock.md#br-stock-010) |
| [BR-STOCK-011](rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish | VERIFIED | [Sinov](coverage/stock.md#br-stock-011) |
| [BR-STOCK-012](rules/stock.md#br-stock-012) | Xomashyo qoldig‘i va hodisalarini ko‘rish | VERIFIED | [Sinov](coverage/stock.md#br-stock-012) |
| [BR-STOCK-013](rules/stock.md#br-stock-013) | Xomashyoni tuzatish | VERIFIED | [Sinov](coverage/stock.md#br-stock-013) |
| [BR-STOCK-014](rules/stock.md#br-stock-014) | Xomashyoni hisobdan yashirish | VERIFIED | [Sinov](coverage/stock.md#br-stock-014) |
| [BR-STOCK-015](rules/stock.md#br-stock-015) | Xomashyo yorlig‘ini qayta chop etish | VERIFIED | [Sinov](coverage/stock.md#br-stock-015) |
| [BR-STOCK-016](rules/stock.md#br-stock-016) | Materialga mos orderni topish | VERIFIED | [Sinov](coverage/stock.md#br-stock-016) |
| [BR-STOCK-017](rules/stock.md#br-stock-017) | Kirim QR dan hujjatni topish | VERIFIED | [Sinov](coverage/stock.md#br-stock-017) |

### Op-TRAIN

[O‘quv buyurtmalari](rules/train.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-TRAIN-001](rules/train.md#br-train-001) | O‘quv rejimini apparatga ulash | VERIFIED | [Sinov](coverage/train.md#br-train-001) |
| [BR-TRAIN-002](rules/train.md#br-train-002) | O‘quv xaritasi va buyurtmasini saqlash | VERIFIED | [Sinov](coverage/train.md#br-train-002) |
| [BR-TRAIN-003](rules/train.md#br-train-003) | O‘quv WIP to‘plamini yaratish va olish | VERIFIED | [Sinov](coverage/train.md#br-train-003) |
| [BR-TRAIN-004](rules/train.md#br-train-004) | O‘quv materialini ulash va Start | IMPLEMENTED | [Sinov](coverage/train.md#br-train-004) |
| [BR-TRAIN-005](rules/train.md#br-train-005) | O‘quv ishini topshirish | VERIFIED | [Sinov](coverage/train.md#br-train-005) |
| [BR-TRAIN-006](rules/train.md#br-train-006) | O‘quv holati va tarixini ko‘rish | IMPLEMENTED | [Sinov](coverage/train.md#br-train-006) |
| [BR-TRAIN-007](rules/train.md#br-train-007) | O‘quv navbatini qayta boshlash | IMPLEMENTED | [Sinov](coverage/train.md#br-train-007) |
| [BR-TRAIN-008](rules/train.md#br-train-008) | O‘quv rasmini yuklash va olib tashlash | IMPLEMENTED | [Sinov](coverage/train.md#br-train-008) |

### Op-PLAN

[Hisob andozasi va birgalikdagi bosma](rules/plan.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-PLAN-001](rules/plan.md#br-plan-001) | Hisob andozasini o‘qish va qayta ishlatish | VERIFIED | [Sinov](coverage/plan.md#br-plan-001) |
| [BR-PLAN-002](rules/plan.md#br-plan-002) | Tezkor andozani saqlash | VERIFIED | [Sinov](coverage/plan.md#br-plan-002) |
| [BR-PLAN-003](rules/plan.md#br-plan-003) | Tezkor andozani o‘chirish | VERIFIED | [Sinov](coverage/plan.md#br-plan-003) |
| [BR-PLAN-004](rules/plan.md#br-plan-004) | Hisob rasmini saqlash va ko‘rish | VERIFIED | [Sinov](coverage/plan.md#br-plan-004) |
| [BR-PLAN-005](rules/plan.md#br-plan-005) | Ko‘p mahsulotli kadrni hisoblash | VERIFIED | [Sinov](coverage/plan.md#br-plan-005) |
| [BR-PLAN-006](rules/plan.md#br-plan-006) | Combo yaratish yoki yangi revision ochish | VERIFIED | [Sinov](coverage/plan.md#br-plan-006) |
| [BR-PLAN-007](rules/plan.md#br-plan-007) | Combo tafsilotini olish | VERIFIED | [Sinov](coverage/plan.md#br-plan-007) |
| [BR-PLAN-008](rules/plan.md#br-plan-008) | Combo bilan orderni tekshirish | VERIFIED | [Sinov](coverage/plan.md#br-plan-008) |
| [BR-PLAN-009](rules/plan.md#br-plan-009) | Bosma tomonini andozadan eslash | IMPLEMENTED | [Sinov](coverage/plan.md#br-plan-009) |

### Op-CATALOG

[Mahsulot va guruh chegarasi](rules/catalog.md) · [Modullar](#modullar)

| ID | Amal | Dalil | Qamrov |
|---|---|---|---|
| [BR-CATALOG-001](rules/catalog.md#br-catalog-001) | Mahsulotni ishlab chiqarish uchun qidirish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-001) |
| [BR-CATALOG-002](rules/catalog.md#br-catalog-002) | Mahsulot yaratish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-002) |
| [BR-CATALOG-003](rules/catalog.md#br-catalog-003) | Mijozni mahsulotga bog‘lash yoki yechish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-003) |
| [BR-CATALOG-004](rules/catalog.md#br-catalog-004) | Mahsulot kodini yoki nomini tuzatish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-004) |
| [BR-CATALOG-005](rules/catalog.md#br-catalog-005) | Katalog mahsulotini o‘chirish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-005) |
| [BR-CATALOG-006](rules/catalog.md#br-catalog-006) | Mahsulot guruhi daraxtini o‘zgartirish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-006) |
| [BR-CATALOG-007](rules/catalog.md#br-catalog-007) | Mahsulotlarni guruhga ko‘chirish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-007) |
| [BR-CATALOG-008](rules/catalog.md#br-catalog-008) | Mahsulot muqovasini almashtirish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-008) |
| [BR-CATALOG-009](rules/catalog.md#br-catalog-009) | Buyurtmaga mijoz ochish | VERIFIED | [Sinov](coverage/catalog.md#br-catalog-009) |
