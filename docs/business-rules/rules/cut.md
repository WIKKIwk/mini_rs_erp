# Tayyorlov kesimi

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-cut) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/cut.md) · [Kirish va SQL](../trace/cut.md) · [Sinovlar](../coverage/cut.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-CUT-001

**Bichim topshirish** — master rejasini jamoa ishiga aylantirish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/submit`](../http/part-11.md#api-263)
- **Shart va natija** Faol master, worker_required, formula varianti, 1–200 order, musbat mikron, en va metr. Variantlar 200 tagacha, joylashuv 100 tagacha. Aralash material uchun CPP sharti.
- **Rad va istisno** O‘lcham, limit, reja yoki material mos emas → rad. Bir xil team, submitted_by va request_id bilan bir xil payload qayta o‘qiladi. O‘zgargan so‘rov faqat pending eski formulasiz rejaga birinchi formulani qo‘shish uchun o‘tadi.
- **Ta’sir va saqlanadigan holat** Formula yozish transactioni, jamoa va navbat lock. Job, request_json va recipe snapshot birga saqlanadi. Keyingi katalog o‘zgarishi mustaqil.
- **ERP** [`src/http/handlers/preparation/cutting_work.rs:48`](../../../src/http/handlers/preparation/cutting_work.rs#L48) `cutting_master` · [`src/core/preparation_parts/cutting_work.rs:108`](../../../src/core/preparation_parts/cutting_work.rs#L108) `validate` · [`src/core/preparation_parts/cutting_work.rs:145`](../../../src/core/preparation_parts/cutting_work.rs#L145) `resolve`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:4`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L4) `preparationSubmitCutting`
- **Saqlash** [`src/db/postgres_preparation/workers.rs:438`](../../../src/db/postgres_preparation/workers.rs#L438) `require_worker_settings` · [`src/db/postgres_preparation/cutting_work.rs:208`](../../../src/db/postgres_preparation/cutting_work.rs#L208) `resolve_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:441`](../../../src/db/postgres_preparation/cutting_work.rs#L441) `submit_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:458`](../../../src/db/postgres_preparation/cutting_work.rs#L458) `submit_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:467`](../../../src/db/postgres_preparation/cutting_work.rs#L467) `submit_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:474`](../../../src/db/postgres_preparation/cutting_work.rs#L474) `submit_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:1142`](../../../src/db/postgres_preparation/cutting_work.rs#L1142) `lock_team_queue`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-001) · [Iz](../trace/cut.md#br-cut-001)
- **O‘zgarish ta’siri** [BR-FORMULA-001](../rules/formula.md#br-formula-001) Retsept kutubxonasi va buyurtma doirasi · [BR-CUT-002](../rules/cut.md#br-cut-002) Bichim va Seriyoni tahrirlash · [BR-CUT-012](../rules/cut.md#br-cut-012) Kadr va variant rejasini tanlash

## BR-CUT-002

**Bichim va Seriyoni tahrirlash** — reja tahrirlarini iz bilan saqlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/cutting/work-map/{id}/edit`](../http/part-12.md#api-266) · [`PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`](../http/part-12.md#api-268) · [`POST /v1/mobile/preparation/cutting/work-map/{id}/seriyo`](../http/part-12.md#api-269) · [`PATCH /v1/mobile/preparation/cutting/work-map/{id}/edit`](../http/part-12.md#api-267)
- **Shart va natija** PUT va Seriyo uchun active pending, mos revision. PUT aralashlik turini saqlaydi. Material o‘zgarmasa formula qolishi mumkin. Seriyo lines va additives ichida almashtiriladi.
- **Rad va istisno** Guided sxemani yo‘qotish, formulasiz reja, bir xil Seriyo yoki topilmagan manba rad. PATCH faqat legacy bo‘sh ombor, completed bo‘lmasin. Bir xil ombor oldin no-op.
- **Ta’sir va saqlanadigan holat** Jamoa lock, tahrir tarixi va revision. PUT uchun job, muallif va so‘rov tekshiriladi. V2 ID, revision va plandan kalit oladi. Seriyoda eski revision qayta o‘tmaydi.
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:128`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L128) `preparationReplaceCuttingSeriyo` · [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:147`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L147) `preparationSaveCuttingEdit`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:411`](../../../src/db/postgres_preparation/cutting_work.rs#L411) `save_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:524`](../../../src/db/postgres_preparation/cutting_work.rs#L524) `edit_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:587`](../../../src/db/postgres_preparation/cutting_work.rs#L587) `set_legacy_cutting_warehouse` · [`src/db/postgres_preparation/cutting_work.rs:732`](../../../src/db/postgres_preparation/cutting_work.rs#L732) `replace_cutting_seriyo` · [`src/db/postgres_preparation/cutting_work.rs:535`](../../../src/db/postgres_preparation/cutting_work.rs#L535) `edit_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:546`](../../../src/db/postgres_preparation/cutting_work.rs#L546) `edit_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:553`](../../../src/db/postgres_preparation/cutting_work.rs#L553) `edit_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:560`](../../../src/db/postgres_preparation/cutting_work.rs#L560) `edit_cutting_plan`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-002) · [Iz](../trace/cut.md#br-cut-002)
- **O‘zgarish ta’siri** [BR-CUT-001](../rules/cut.md#br-cut-001) Bichim topshirish · [BR-CUT-008](../rules/cut.md#br-cut-008) Bichim natijasini kirim qilish · [BR-FORMULA-002](../rules/formula.md#br-formula-002) Shnek tarkibini yozish va o‘chirish

## BR-CUT-003

**Bichim navbatini siljitish** — jamoaning bajarish tartibini boshqarish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/cutting/work-map`](../http/part-11.md#api-264) · [`POST /v1/mobile/preparation/cutting/work-map/sequence`](../http/part-12.md#api-271)
- **Shart va natija** Master, yangi sequence_version, active, formulali pending yoki paused. before_id boshqa mos ish yoki oxir uchun null. sequence_version bu team, ko‘chadigan yoki to‘sadigan ishlarning tartiblangan ID lari va to‘siq belgisi bo‘yicha SHA-256. Har job ning hamma maydoni unga kirmaydi.
- **Rad va istisno** in_progress, freeze_requested va early_close_requested to‘siq. Noto‘g‘ri ID invalid, eski versiya conflict.
- **Ta’sir va saqlanadigan holat** nearest_allowed_sequence natijasi teng bo‘lsa no-op. Jamoa lock ostida queue_position yoziladi. Tartib o‘zgarishi o‘zi apparatni bo‘shatmaydi.
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:173`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L173) `preparationMoveCuttingSequence`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:119`](../../../src/db/postgres_preparation/cutting_work.rs#L119) `sequence_version` · [`src/db/postgres_preparation/cutting_work.rs:138`](../../../src/db/postgres_preparation/cutting_work.rs#L138) `is_movable` · [`src/db/postgres_preparation/cutting_work.rs:677`](../../../src/db/postgres_preparation/cutting_work.rs#L677) `move_cutting_sequence` · [`src/db/postgres_preparation/cutting_work.rs:708`](../../../src/db/postgres_preparation/cutting_work.rs#L708) `move_cutting_sequence` · [`src/db/postgres_preparation/cutting_work.rs:122`](../../../src/db/postgres_preparation/cutting_work.rs#L122) `sequence_version` · [`src/db/postgres_preparation/cutting_work.rs:684`](../../../src/db/postgres_preparation/cutting_work.rs#L684) `move_cutting_sequence` · [`src/db/postgres_preparation/cutting_work.rs:686`](../../../src/db/postgres_preparation/cutting_work.rs#L686) `move_cutting_sequence` · [`src/db/postgres_preparation/cutting_work.rs:693`](../../../src/db/postgres_preparation/cutting_work.rs#L693) `move_cutting_sequence`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-003) · [Iz](../trace/cut.md#br-cut-003)
- **O‘zgarish ta’siri** [BR-CUT-004](../rules/cut.md#br-cut-004) Bichim Start va Resume · [BR-QUEUE-004](../rules/queue.md#br-queue-004) Bitta o‘rinni siljitish

## BR-CUT-004

**Bichim Start va Resume** — navbat boshini aniq ishchiga biriktirish. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`GET /v1/mobile/preparation/cutting/queue`](../http/part-11.md#api-260) · [`POST /v1/mobile/preparation/cutting/queue/{id}/action`](../http/part-11.md#api-261)
- **Shart va natija** Faol tayyorlov_ishchisi, faol membership.apparatus = preparation, jamoa, active, formula, joriy revision. Band ish, bo‘lmasa birinchi ko‘chadigan ish. pending → Start, paused → Resume, natija in_progress.
- **Rad va istisno** Begona worker_id, boshqa jamoa yoki apparat rad. Master worker buyrug‘ini bera olmaydi. Birinchi da’vodan keyin shu jamoadagi ikkinchi ishchi ham davom ettirolmaydi.
- **Ta’sir va saqlanadigan holat** Team lock, COALESCE bilan birinchi worker va started_at qoladi. Revision va event qo‘shiladi. Replay worker va command bo‘yicha, recorded_rolls solishtirilmaydi. Joriy job qaytadi.
- **ERP** [`src/http/handlers/preparation/cutting_work.rs:35`](../../../src/http/handlers/preparation/cutting_work.rs#L35) `require_cutting_worker` · [`src/core/preparation_parts/cutting_work.rs:420`](../../../src/core/preparation_parts/cutting_work.rs#L420) `next`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:245`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245) `preparationCuttingDaily`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:988`](../../../src/db/postgres_preparation/cutting_work.rs#L988) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1051`](../../../src/db/postgres_preparation/cutting_work.rs#L1051) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1112`](../../../src/db/postgres_preparation/cutting_work.rs#L1112) `worker_team` · [`src/db/postgres_preparation/cutting_work.rs:997`](../../../src/db/postgres_preparation/cutting_work.rs#L997) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1002`](../../../src/db/postgres_preparation/cutting_work.rs#L1002) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1013`](../../../src/db/postgres_preparation/cutting_work.rs#L1013) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1053`](../../../src/db/postgres_preparation/cutting_work.rs#L1053) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1074`](../../../src/db/postgres_preparation/cutting_work.rs#L1074) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1142`](../../../src/db/postgres_preparation/cutting_work.rs#L1142) `lock_team_queue`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-004) · [Iz](../trace/cut.md#br-cut-004)
- **O‘zgarish ta’siri** [BR-CUT-005](../rules/cut.md#br-cut-005) Bichim Pause va astatka · [BR-PREP-006](../rules/prep.md#br-prep-006) Ishchini kesimga o‘tkazish · [BR-PAUSE-002](../rules/pause.md#br-pause-002) Resume

## BR-CUT-005

**Bichim Pause va astatka** — rulonni yechmay to‘xtash yoki qoldiq berish. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/queue/{id}/action`](../http/part-11.md#api-261)
- **Shart va natija** Ega in_progress → Pause → paused. Remainder in_progress yoki paused da musbat va chekli metr bilan holatni saqlaydi. Musbat astatka topshirilganda, jumladan ishni tugatishda, `remainder_order_id` shu bichimdagi buyurtmani ko‘rsatadi.
- **Rad va istisno** Oddiy Pause ga note, rolls yoki remainder berish, Remainder ga nol yoki rolls berish rad. Control active bo‘lishi kerak.
- **Ta’sir va saqlanadigan holat** Event va revision qo‘shiladi. paused va roll_detached false mashinani band qiladi. Boshqa ishning navbatdagi holati o‘zi yetarli emas.
- **ERP** [`src/core/preparation_parts/cutting_work.rs:420`](../../../src/core/preparation_parts/cutting_work.rs#L420) `next` · [`src/core/preparation_parts/cutting_work.rs:471`](../../../src/core/preparation_parts/cutting_work.rs#L471) `validate`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:245`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245) `preparationCuttingDaily`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:149`](../../../src/db/postgres_preparation/cutting_work.rs#L149) `occupies_machine` · [`src/db/postgres_preparation/cutting_work.rs:1032`](../../../src/db/postgres_preparation/cutting_work.rs#L1032) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1072`](../../../src/db/postgres_preparation/cutting_work.rs#L1072) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1002`](../../../src/db/postgres_preparation/cutting_work.rs#L1002) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1013`](../../../src/db/postgres_preparation/cutting_work.rs#L1013) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1024`](../../../src/db/postgres_preparation/cutting_work.rs#L1024) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1034`](../../../src/db/postgres_preparation/cutting_work.rs#L1034) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1078`](../../../src/db/postgres_preparation/cutting_work.rs#L1078) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1142`](../../../src/db/postgres_preparation/cutting_work.rs#L1142) `lock_team_queue`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-005) · [Iz](../trace/cut.md#br-cut-005)
- **O‘zgarish ta’siri** [BR-CUT-004](../rules/cut.md#br-cut-004) Bichim Start va Resume · [BR-CUT-006](../rules/cut.md#br-cut-006) Rulonni ajratish va bichimni tugatish

## BR-CUT-006

**Rulonni ajratish va bichimni tugatish** — haqiqiy mahsulotni yozib uskunani bo‘shatish. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/queue/{id}/action`](../http/part-11.md#api-261)
- **Shart va natija** in_progress yoki paused. DetachRoll rulon bilan, remainder bermay → paused va roll_detached. Complete chekli remainder ≥ 0 bilan → completed.
- **Rad va istisno** Oldin ajratilgan rulon bo‘lmasa va yangi rulon yo‘q bo‘lsa Complete uchun izoh shart. Ajratilgan holatda ikkinchi detach yoki yangi rolls rad. Nazorat so‘rovida faqat detach o‘tadi.
- **Ta’sir va saqlanadigan holat** Ajratish hodisasi pause deb yoziladi, command aniq amal va recorded_rolls ni saqlaydi. Resume roll_detached ni tushiradi. Early close so‘rovida detach birdan completed qiladi.
- **ERP** [`src/core/preparation_parts/cutting_work.rs:487`](../../../src/core/preparation_parts/cutting_work.rs#L487) `validate`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:245`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245) `preparationCuttingDaily`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:1023`](../../../src/db/postgres_preparation/cutting_work.rs#L1023) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1039`](../../../src/db/postgres_preparation/cutting_work.rs#L1039) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1082`](../../../src/db/postgres_preparation/cutting_work.rs#L1082) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1013`](../../../src/db/postgres_preparation/cutting_work.rs#L1013) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1027`](../../../src/db/postgres_preparation/cutting_work.rs#L1027) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1068`](../../../src/db/postgres_preparation/cutting_work.rs#L1068) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1083`](../../../src/db/postgres_preparation/cutting_work.rs#L1083) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1142`](../../../src/db/postgres_preparation/cutting_work.rs#L1142) `lock_team_queue`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-006) · [Iz](../trace/cut.md#br-cut-006)
- **O‘zgarish ta’siri** [BR-CUT-007](../rules/cut.md#br-cut-007) Bichimni muzlatish, erta yopish yoki bekor qilish · [BR-CUT-008](../rules/cut.md#br-cut-008) Bichim natijasini kirim qilish

## BR-CUT-007

**Bichimni muzlatish, erta yopish yoki bekor qilish** — master nazoratini apparat egasi bilan muvofiqlashtirish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/work-map/{id}/control`](../http/part-12.md#api-265)
- **Shart va natija** Joriy revision. active va band → freeze_requested yoki early_close_requested. Bo‘sh → frozen yoki early_closed. Cancel faqat active pending. CloseEarly uchun pending emas va 1–2000 belgili sabab.
- **Rad va istisno** completed, eski revision, band formulasiz freeze yoki erta yopish rad. CancelFreeze faqat freeze_requested, Unfreeze faqat frozen dan active ga.
- **Ta’sir va saqlanadigan holat** Revision, control_note va hodisa. early_closed da status completed va vaqt yoziladi. So‘rovli bosqichdan egasining detach amali chiqaradi. Early close ni qaytarish yo‘li shu enumda yo‘q.
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:115`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L115) `preparationControlCutting`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:149`](../../../src/db/postgres_preparation/cutting_work.rs#L149) `occupies_machine` · [`src/db/postgres_preparation/cutting_work.rs:780`](../../../src/db/postgres_preparation/cutting_work.rs#L780) `control_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:806`](../../../src/db/postgres_preparation/cutting_work.rs#L806) `control_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:1033`](../../../src/db/postgres_preparation/cutting_work.rs#L1033) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:788`](../../../src/db/postgres_preparation/cutting_work.rs#L788) `control_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:790`](../../../src/db/postgres_preparation/cutting_work.rs#L790) `control_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:800`](../../../src/db/postgres_preparation/cutting_work.rs#L800) `control_cutting_job` · [`src/db/postgres_preparation/cutting_work.rs:1041`](../../../src/db/postgres_preparation/cutting_work.rs#L1041) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1142`](../../../src/db/postgres_preparation/cutting_work.rs#L1142) `lock_team_queue`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-007) · [Iz](../trace/cut.md#br-cut-007)
- **O‘zgarish ta’siri** [BR-CUT-006](../rules/cut.md#br-cut-006) Rulonni ajratish va bichimni tugatish · [BR-MAP-003](../rules/map.md#br-map-003) Freeze so‘rovi

## BR-CUT-008

**Bichim natijasini kirim qilish** — haqiqiy rulon va uning kelib chiqishini bog‘lash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/queue/{id}/action`](../http/part-11.md#api-261)
- **Shart va natija** 500 tagacha rulon, musbat en va metr, kg ≥ 0.100. order_id berilsa zakaz- prefiksi, planda bor va eni mos. Ombor joriy team masteriga biriktirilgan, guruh ham chiqindi ham emas.
- **Rad va istisno** variant_index rad. Bir ma’noli Rulon kodi kerak, aniq ID ustun. Mos kelmagan ombor yoki buyurtma kirimni to‘xtatadi.
- **Ta’sir va saqlanadigan holat** order_id bo‘lmasa guided_roll saqlanishi mumkin. Yangi EPC, master actor_ref va haqiqiy ishchi bilan GScale kirimi. Job, event va kirim bitta transactionda.
- **ERP** [`src/core/preparation_parts/cutting_work.rs:514`](../../../src/core/preparation_parts/cutting_work.rs#L514) `validate` · [`crates/mini_rs_gscale_domain/src/service.rs:20`](../../../crates/mini_rs_gscale_domain/src/service.rs#L20) `MIN_BATCH_QTY_KG`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:245`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245) `preparationCuttingDaily`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:302`](../../../src/db/postgres_preparation/cutting_work.rs#L302) `cutting_receipt_item` · [`src/db/postgres_preparation/cutting_work.rs:329`](../../../src/db/postgres_preparation/cutting_work.rs#L329) `post_cutting_rolls` · [`src/db/postgres_preparation/cutting_work.rs:1059`](../../../src/db/postgres_preparation/cutting_work.rs#L1059) `apply_cutting_command` · [`src/db/postgres_gscale_receipt.rs:193`](../../../src/db/postgres_gscale_receipt.rs#L193) `cutting_receipt_label` · [`src/db/postgres_gscale_receipt.rs:160`](../../../src/db/postgres_gscale_receipt.rs#L160) `post_cutting_receipt` · [`src/db/postgres_gscale_receipt.rs:95`](../../../src/db/postgres_gscale_receipt.rs#L95) `upsert_raw_material_stock_tx` · [`src/db/postgres_preparation/cutting_work.rs:1019`](../../../src/db/postgres_preparation/cutting_work.rs#L1019) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1063`](../../../src/db/postgres_preparation/cutting_work.rs#L1063) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1092`](../../../src/db/postgres_preparation/cutting_work.rs#L1092) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1142`](../../../src/db/postgres_preparation/cutting_work.rs#L1142) `lock_team_queue`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-008) · [Iz](../trace/cut.md#br-cut-008)
- **O‘zgarish ta’siri** [BR-CUT-009](../rules/cut.md#br-cut-009) Bichim yorlig‘ini chop etish · [BR-CUT-010](../rules/cut.md#br-cut-010) Eski rulon uchun Rezka sxemasi · [BR-SPLIT-001](../rules/split.md#br-split-001) Bo‘linadigan rulonni skanerlash · [BR-BATCH-007](../rules/batch.md#br-batch-007) Partiyasiz QR kirimi · [BR-HISTORY-005](../rules/history.md#br-history-005) Tayyorlov jurnalini guruhlash

## BR-CUT-009

**Bichim yorlig‘ini chop etish** — tayyor kirimdan qayta yorliq olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/queue/{id}/action`](../http/part-11.md#api-261) · [`POST /v1/mobile/preparation/cutting/queue/{id}/label`](../http/part-11.md#api-262)
- **Shart va natija** Inline Bluetooth uchun bir rulon, xp-p323b va label. Qayta olishda job egasi, amaldagi preparation membership, faol ishchi, credential va mos submitted receipt hamda produced_by_ref.
- **Rad va istisno** Boshqa barcode yoki ishchi rad. Chop tayyorlash xatosi saqlangan natijani bekor qilmaydi. Alohida label so‘rovining xatolari HTTP ga akslanadi.
- **Ta’sir va saqlanadigan holat** Commitdan so‘ng print payload ixtiyoriy. Labelni qayta olish yangi kirim bermaydi. Jismoniy chiqish soni tasdiqlanmagan.
- **ERP** [`src/core/preparation_parts/cutting_work.rs:477`](../../../src/core/preparation_parts/cutting_work.rs#L477) `validate` · [`src/http/handlers/preparation/cutting_work.rs:363`](../../../src/http/handlers/preparation/cutting_work.rs#L363) `apply_cutting_action` · [`src/http/handlers/preparation/cutting_work.rs:397`](../../../src/http/handlers/preparation/cutting_work.rs#L397) `cutting_roll_label`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:40`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L40) `preparationCuttingRollLabel`
- **Saqlash** [`src/db/postgres_gscale_receipt.rs:193`](../../../src/db/postgres_gscale_receipt.rs#L193) `cutting_receipt_label` · [`src/db/postgres_preparation/cutting_work.rs:1010`](../../../src/db/postgres_preparation/cutting_work.rs#L1010) `apply_cutting_command` · [`src/db/postgres_preparation/cutting_work.rs:1020`](../../../src/db/postgres_preparation/cutting_work.rs#L1020) `apply_cutting_command`
- **Tekshiruv** **ERP** [`bluetooth_print_requires_one_roll_and_supported_printer`:588](../../../src/core/preparation_parts/cutting_work.rs#L588) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-009) · [Iz](../trace/cut.md#br-cut-009)
- **O‘zgarish ta’siri** [BR-CUT-008](../rules/cut.md#br-cut-008) Bichim natijasini kirim qilish · [BR-QR-004](../rules/qr.md#br-qr-004) QR qayta chop etish

## BR-CUT-010

**Eski rulon uchun Rezka sxemasi** — avvalgi bichimni boshqariladigan bo‘lishga tayyorlash. **IMPLEMENTED** · ERP alohida

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/rezka-machines`](../http/part-14.md#api-319) · [`GET /v1/mobile/preparation/rezka-layout`](../http/part-14.md#api-317) · [`PUT /v1/mobile/preparation/rezka-layout`](../http/part-14.md#api-318)
- **Shart va natija** Master bergan reja va submitted receipt. available yoki on_paddon, musbat o‘lchamlar, sxemasiz va ishlatilmagan rulon. Variantsiz 2–100 kadr.
- **Rad va istisno** Band, boshqa ombor, transfer yoki assignment izi, avvalgi sxema yoki eski updated_at revision rad. Kadrlar soni va joyi reja bilan mos bo‘lsin. Receipt actor_ref va job submitted_by ayni master bo‘lishi zarur. Receipt ichidagi order_id va stock reserved_order_id ham bo‘sh bo‘lishi kerak.
- **Ta’sir va saqlanadigan holat** Tasdiqda stock FOR UPDATE, setup o‘qiladi va guided_roll stockka yoziladi. Yangi variantli rejaga tatbiq etilmaydi. V2 bevosita URL topilmadi.
- **ERP** [`src/http/handlers/preparation/apparatus_settings.rs:83`](../../../src/http/handlers/preparation/apparatus_settings.rs#L83) `rezka_machines` · [`src/http/handlers/preparation/apparatus_settings.rs:116`](../../../src/http/handlers/preparation/apparatus_settings.rs#L116) `confirm_legacy_rezka_layout` · [`src/core/preparation_parts/cutting_work.rs:297`](../../../src/core/preparation_parts/cutting_work.rs#L297) `build_guided_roll`
- **Saqlash** [`src/db/postgres_preparation/guided_rezka.rs:10`](../../../src/db/postgres_preparation/guided_rezka.rs#L10) `legacy_rezka_layout` · [`src/db/postgres_preparation/guided_rezka.rs:58`](../../../src/db/postgres_preparation/guided_rezka.rs#L58) `legacy_rezka_layout` · [`src/db/postgres_preparation/guided_rezka.rs:27`](../../../src/db/postgres_preparation/guided_rezka.rs#L27) `legacy_rezka_layout` · [`src/db/postgres_preparation/guided_rezka.rs:34`](../../../src/db/postgres_preparation/guided_rezka.rs#L34) `legacy_rezka_layout` · [`src/db/postgres_preparation/guided_rezka.rs:38`](../../../src/db/postgres_preparation/guided_rezka.rs#L38) `legacy_rezka_layout` · [`src/db/postgres_preparation/guided_rezka.rs:53`](../../../src/db/postgres_preparation/guided_rezka.rs#L53) `legacy_rezka_layout` · [`src/db/postgres_preparation/guided_rezka.rs:59`](../../../src/db/postgres_preparation/guided_rezka.rs#L59) `legacy_rezka_layout`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-010) · [Iz](../trace/cut.md#br-cut-010)
- **O‘zgarish ta’siri** [BR-CUT-012](../rules/cut.md#br-cut-012) Kadr va variant rejasini tanlash · [BR-SPLIT-001](../rules/split.md#br-split-001) Bo‘linadigan rulonni skanerlash

## BR-CUT-011

**Bichim tarixi va kunlik ish** — jamoa tarixi bilan xodimning kunini ajratish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/cutting/history`](../http/part-11.md#api-258) · [`GET /v1/mobile/preparation/cutting/daily`](../http/part-11.md#api-257) · [`GET /v1/mobile/preparation/cutting/work-map/completed`](../http/part-12.md#api-270) · [`GET /v1/mobile/preparation/cutting/live`](../http/part-11.md#api-259)
- **Shart va natija** Faol ishchi jamoa tarixida completed yoki pause, complete hodisasiga ega ochiq ishlarni ko‘radi. Daily o‘zining Toshkent kunidagi completed ishlari, large yoki small da o‘z apparatidagi split. Master completed ro‘yxati jamoa bo‘yicha.
- **Rad va istisno** History limit 0 cheksiz yoki 5,10,20,50. V2 eski javob uchun 100 talik tarix kunni to‘liq bermasa xato beradi. Live da uzilgan revision yoki begona ID lar rad.
- **Ta’sir va saqlanadigan holat** O‘qish, snapshot va delta. V2 job tartibi hamda sequence_version yangilanadi. Remainder kunlik hisobida event sanasi alohida.
- **ERP** [`src/http/handlers/preparation/cutting_work.rs:185`](../../../src/http/handlers/preparation/cutting_work.rs#L185) `stream_cutting` · [`src/http/handlers/preparation/cutting_work.rs:286`](../../../src/http/handlers/preparation/cutting_work.rs#L286) `cutting_history`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:62`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L62) `preparationCuttingLive` · [`lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:202`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L202) `preparationCuttingDaily`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:841`](../../../src/db/postgres_preparation/cutting_work.rs#L841) `completed_cutting_work` · [`src/db/postgres_preparation/cutting_work.rs:880`](../../../src/db/postgres_preparation/cutting_work.rs#L880) `cutting_history` · [`src/db/postgres_preparation/cutting_work.rs:914`](../../../src/db/postgres_preparation/cutting_work.rs#L914) `cutting_daily` · [`src/db/postgres_preparation/cutting_work.rs:960`](../../../src/db/postgres_preparation/cutting_work.rs#L960) `daily_cutting_remainders`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-011) · [Iz](../trace/cut.md#br-cut-011)
- **O‘zgarish ta’siri** [BR-WASTE-001](../rules/waste.md#br-waste-001) Kunlik chiqindini o‘qish · [BR-SYNC-001](../rules/sync.md#br-sync-001) Ishchi navbatidan sahifa olish

## BR-CUT-012

**Kadr va variant rejasini tanlash** — rulon enini to‘ldirish va ortiqcha metrni nazorat qilish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/cutting/submit`](../http/part-11.md#api-263) · [`PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`](../http/part-12.md#api-268)
- **Shart va natija** V2 avtomatik va qo‘lda kadr teradi, mikron qo‘shimchasi va limitni hisobga oladi. ERP talab, kadr, metr, variant budjeti va apparat oralig‘ini qayta tekshiradi.
- **Kadrlar tartibi** Master ikkala lineykada ham kadrni yonga surishi mumkin. `lane_order` chapdan o‘ngga buyurtma IDlarini va buyurtmasiz kadrlarni (`@0`, `@1`, …) saqlaydi. Bir buyurtmaning kadrlari o‘z metraji, qulfi va astatkasi bilan ko‘chadi. ERP kadrlar tarkibini tekshiradi va tanlangan ketma-ketlikni rezka navbatida ham saqlaydi.
- **Qo‘lda bichish** — `manual_cut: true` bo‘lsa, buyurtma kadrining astatkasi variant limitiga kirmaydi. Bo‘sh en uchun variant va hadavoy qoidalari saqlanadi. Bichim tahrirlanganda rejim o‘zgarmaydi. Keng rulonning `lane_astatka` tafsiloti oldingi yurish va ishchi kiritgan haqiqiy metraj bo‘yicha hisoblanadi. Har bir kadrdagi qoldiq manba buyurtmasiga bog‘lanadi. Bitta jismoniy rulon bitta QR va bitta o‘lchangan vazn bilan kirim qilinadi. 14 000 m talab, 20 000 m yurish va 5 000 m dan to‘rtta rulonda shu kadr astatkasi mos ravishda 0, 0, 1 000 va 5 000 m bo‘ladi.
- **Hadavoy** Kamida bitta buyurtmali bichimda har bir `hadavoy: true` varianti alohida zaxira kadri. `lanes = 1`, `order_id` va `lane_index` bo‘sh. Eni katalogdagi buyurtmaga bog‘liq emas. `metres_per_lane` avval keng rulon metrajiga teng, master uni o‘zgartira oladi. Eng uzun kadr keng rulon metrajini belgilaydi. Hadavoyning faqat ortiqcha qismi variant limitiga kiradi. Rezka yoqilganda sxema hadavoyni ham qamraydi, yakuniy rulon buyurtmasiz zaxiraga tushadi.
- **Rad va istisno** Enlar oralig‘i tashqarisi, orderga bog‘langan takror variant yoki budjet ortishi rad. Rezka yoqilganda 2–100 kadrli oddiy va buyurtmaga bog‘langan astatkali bichim uchun avtomatik sxema tuziladi. Astatka mavjud kadrning oxirgi qismi hisoblanadi. Keng va oraliq rulonlar uni keyingi kesimga uzatadi. Yakuniy chiqish metrajidan hisoblangan astatka buyurtma va QR bo‘yicha alohida qayd qilinadi. Buyurtma metrajiga faqat uning asosiy qismi kiradi.
- **Ta’sir va saqlanadigan holat** Mobil taklif stock yozmaydi. ERP qabul qilgan reja guided_roll va buyurtma o‘lchamlarini saqlaydi. Avvalgi joylashuv mos qismi qayta ishlatiladi.
- **ERP** [`src/core/preparation_parts/cutting_work.rs:145`](../../../src/core/preparation_parts/cutting_work.rs#L145) `resolve` · [`src/core/preparation_parts/cutting_work.rs:233`](../../../src/core/preparation_parts/cutting_work.rs#L233) `guided_roll` · [`src/core/preparation_parts/cutting_work.rs:257`](../../../src/core/preparation_parts/cutting_work.rs#L257) `automatic_guided_roll`
- **V2** [`lib/src/features/preparation/logic/preparation_cutting.dart:234`](../../../../accord_mobile_v2/lib/src/features/preparation/logic/preparation_cutting.dart#L234) `planCuttingRuns` · [`lib/src/features/preparation/logic/preparation_cutting.dart:442`](../../../../accord_mobile_v2/lib/src/features/preparation/logic/preparation_cutting.dart#L442) `_planCuttingVariants`
- **Saqlash** [`src/db/postgres_preparation/cutting_work.rs:249`](../../../src/db/postgres_preparation/cutting_work.rs#L249) `resolve_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:559`](../../../src/db/postgres_preparation/cutting_work.rs#L559) `edit_cutting_plan` · [`src/db/postgres_preparation/cutting_work.rs:560`](../../../src/db/postgres_preparation/cutting_work.rs#L560) `edit_cutting_plan`
- **Tekshiruv** **V2** [`micron allowance is reserved once per parent and uses the saved range`:38](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L38) · o‘tdi [V09](../test-runs.md#v09). [Testlar va yetishmagan ssenariy](../coverage/cut.md#br-cut-012) · [Iz](../trace/cut.md#br-cut-012)
- **O‘zgarish ta’siri** [BR-CUT-001](../rules/cut.md#br-cut-001) Bichim topshirish · [BR-PREP-003](../rules/prep.md#br-prep-003) Apparat sozlamasini saqlash
