# Navbat va reja

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-queue) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/queue.md) · [Kirish va SQL](../trace/queue.md) · [Sinovlar](../coverage/queue.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-QUEUE-001

**Navbatni yig‘ish** — ko‘rinadigan buyurtmalar tartibi. **CONFLICT** · [C-01](../inconsistencies.md#c-01) · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/sequence`](../http/part-07.md#api-156)
- **Shart va natija** Saqlangan ko‘rinadigan ID lar tartibi → eng eski birinchi bo‘lib yetishmaganlari oxirga qo‘shiladi. Manba newest-first.
- **Rad va istisno** Bo‘sh ID, dublikat, chiqarilgan frozen, yo‘q order tashlanadi. Tanlanmagan bosma uskunalar filtrlanadi.
- **Ta’sir va saqlanadigan holat** Hisoblangan ketma-ketlikning o‘zi bazaga yozilmaydi. Parallel o‘zgarishda versiyani tekshirish zarur. Umumiy nazorat va o‘qishlar solishtiruvi E01 va E02 da mos kelmadi.
- **ERP** [`src/core/production_map/queue/sequence.rs:12`](../../../src/core/production_map/queue/sequence.rs#L12) `effective_apparatus_sequence_excluding` · [`src/core/production_map/queue/service_parts/apparatus_sequences.rs:8`](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L8) `effective_apparatus_sequences` · [`src/http/handlers/admin/production_maps_parts/part_02.rs:71`](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L71) `production_map_sequence`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart:96`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L96) `_loadProductionMapQueueSnapshot`
- **Saqlash** [`src/db/postgres_production_map/catalog/catalog.rs:384`](../../../src/db/postgres_production_map/catalog/catalog.rs#L384) `load_apparatus_sequences`
- **Tekshiruv** [Tafovut](../inconsistencies.md#c-01). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-001) · [Iz](../trace/queue.md#br-queue-001)
- **O‘zgarish ta’siri** [BR-QUEUE-002](../rules/queue.md#br-queue-002) Navbat ustuvorligi · [BR-QUEUE-004](../rules/queue.md#br-queue-004) Bitta o‘rinni siljitish

## BR-QUEUE-002

**Navbat ustuvorligi** — Start va Resume o‘rnini tanlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140)
- **Shart va natija** Strict → avval in_progress yoki print_preflight, aks holda birinchi pending yoki paused. Free pick → boshqa faol ish bo‘lmasa tanlash mumkin.
- **Rad va istisno** Strictda tashqi ID va navbatsiz boshlash rad. Ikkala rejimda boshqa active ikkinchi Start yoki Resume ni to‘sadi. Paused uskunani egallamaydi.
- **Ta’sir va saqlanadigan holat** Stop va hisobotga first sharti qo‘yilmagan. Holat topilmasa pending. Rad etilganida state mapga insert yo‘q.
- **ERP** [`src/core/production_map/queue/sequence.rs:50`](../../../src/core/production_map/queue/sequence.rs#L50) `first_actionable_order_id` · [`src/core/production_map/queue/actions.rs:7`](../../../src/core/production_map/queue/actions.rs#L7) `apply_queue_action` · [`src/core/production_map/queue/actions.rs:30`](../../../src/core/production_map/queue/actions.rs#L30) `apply_unordered_queue_action` · [`src/core/production_map/queue/state.rs:47`](../../../src/core/production_map/queue/state.rs#L47) `is_active`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart:274`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart#L274) `allows`
- **Saqlash** [`migrations/postgres/0001_mini_erp_foundation.sql:259`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L259) `mini_queue_states`
- **Tekshiruv** **ERP** [`strict_queue_start_and_resume_follow_the_current_sequence`:104](../../../src/core/production_map/queue_state/tests.rs#L104) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-002) · [Iz](../trace/queue.md#br-queue-002)
- **O‘zgarish ta’siri** [BR-QUEUE-003](../rules/queue.md#br-queue-003) Siyosatni almashtirish · [BR-RUN-001](../rules/run.md#br-run-001) Start · [BR-PAUSE-001](../rules/pause.md#br-pause-001) Oddiy Pause · [BR-PAUSE-004](../rules/pause.md#br-pause-004) Temporary Resume · [BR-MAP-017](../rules/map.md#br-map-017) Buyurtmani o‘chirish · [BR-SYNC-001](../rules/sync.md#br-sync-001) Ishchi navbatidan sahifa olish

## BR-QUEUE-003

**Siyosatni almashtirish** — uskunaning canonical sozlamasini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/queue-policies`](../http/part-06.md#api-141) · [`PUT /v1/mobile/admin/production-maps/queue-policies`](../http/part-06.md#api-142)
- **Shart va natija** AdminAccess yoki ProductionMapManage bilan mavjud apparatus_id va expected_revision → operational policy ichidagi queue yangilanadi.
- **Rad va istisno** O‘qish huquqi PUT uchun yetmaydi. Noma’lum uskuna apparatus_not_found.
- **Ta’sir va saqlanadigan holat** Joriy material policy ko‘chiriladi. Oldingi ekrandagi action ro‘yxati yangi intizomga dalil emas.
- **ERP** [`src/http/handlers/admin/production_maps_parts/production_map_queue_policies.rs:35`](../../../src/http/handlers/admin/production_maps_parts/production_map_queue_policies.rs#L35) `production_map_queue_policies` · [`src/core/production_map/queue/service_parts/apparatus_sequences.rs:449`](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L449) `apparatus_queue_policy_records`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart:261`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L261) `adminUpdateApparatusQueuePolicy`
- **Saqlash** [`src/db/postgres_canonical_apparatus/projections.rs:104`](../../../src/db/postgres_canonical_apparatus/projections.rs#L104) `write_queue`
- **Tekshiruv** **V2** [`canonical queue policy write sends an idempotency key`:177](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L177) · o‘tdi [V04](../test-runs.md#v04). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-003) · [Iz](../trace/queue.md#br-queue-003)
- **O‘zgarish ta’siri** [BR-QUEUE-002](../rules/queue.md#br-queue-002) Navbat ustuvorligi · [BR-MACHINE-001](../rules/machine.md#br-machine-001) Uskuna doirasini olish

## BR-QUEUE-004

**Bitta o‘rinni siljitish** — parallel qayta tartiblashni aniqlash. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/sequence`](../http/part-07.md#api-157) · [`PUT /v1/mobile/admin/production-maps/sequence`](../http/part-07.md#api-158)
- **Shart va natija** AdminAccess yoki ProductionMapManage. expected_version, actor va idempotency_key bilan before yoki after, ikkalasi yo‘q bo‘lsa oxiri. Aktiv to‘siq yoniga moslanishi mumkin.
- **Rad va istisno** Frozen, begona uskuna, eski versiya yoki yo‘q anchor rad. Saqlangan request bilan bir xil takror oldingi natijani oladi, o‘zgargani rad.
- **Ta’sir va saqlanadigan holat** O‘zgarishda sequence revision, event, base_version va version. Natija receipt bilan saqlanadi. PUT moved_order_id ham shu yo‘lga tushadi.
- **ERP** [`src/http/handlers/admin/production_maps_parts/part_02.rs:263`](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L263) `production_map_sequence` · [`src/core/production_map/sequence_move.rs:195`](../../../src/core/production_map/sequence_move.rs#L195) `apply` · [`src/core/production_map/queue/service_parts/apparatus_sequences.rs:184`](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L184) `save_apparatus_sequence`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_sequence_move.dart:21`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L21) `adminMoveProductionMapSequence`
- **Saqlash** [`src/db/postgres_production_map/sequence_move.rs:75`](../../../src/db/postgres_production_map/sequence_move.rs#L75) `commit_once` · [`src/db/postgres_production_map/sequence_move.rs:156`](../../../src/db/postgres_production_map/sequence_move.rs#L156) `commit_once` · [`src/db/postgres_production_map/sequence_move.rs:196`](../../../src/db/postgres_production_map/sequence_move.rs#L196) `commit_once` · [`src/db/postgres_production_map/sequence_move.rs:72`](../../../src/db/postgres_production_map/sequence_move.rs#L72) `commit_once` · [`src/db/postgres_production_map/sequence_move.rs:86`](../../../src/db/postgres_production_map/sequence_move.rs#L86) `commit_once`
- **Tekshiruv** **ERP** [`canonical_delta_when_clamped_by_active_order_never_violates_barrier`:382](../../../src/core/production_map/sequence_move.rs#L382) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-004) · [Iz](../trace/queue.md#br-queue-004)
- **O‘zgarish ta’siri** [BR-QUEUE-001](../rules/queue.md#br-queue-001) Navbatni yig‘ish · [BR-QUEUE-005](../rules/queue.md#br-queue-005) Butun navbatni yozish · [BR-PAUSE-003](../rules/pause.md#br-pause-003) Temporary Pause

## BR-QUEUE-005

**Butun navbatni yozish** — to‘liq ro‘yxat chegarasi. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`PUT /v1/mobile/admin/production-maps/sequence`](../http/part-07.md#api-158)
- **Shart va natija** moved_order_id siz canonical uskuna va shu uskunaga ko‘rinadigan orderlar → apparat guard ostida ro‘yxat.
- **Rad va istisno** Faol preflight, noma’lum yoki boshqa uskunadagi order bloklaydi. moved_order_id bo‘lsa dublikat ham rad.
- **Ta’sir va saqlanadigan holat** To‘siqlar tekshirilgach put_apparatus_sequence. To‘liq yozuvga POST receipt kafolatini ko‘chirmang.
- **ERP** [`src/http/handlers/admin/production_maps_parts/part_02.rs:318`](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L318) `production_map_sequence` · [`src/core/production_map/queue/service_parts/apparatus_sequences.rs:114`](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L114) `save_apparatus_sequence` · [`src/core/production_map/queue/service_parts/apparatus_sequences.rs:246`](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L246) `save_apparatus_sequence`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart:423`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L423) `adminSaveProductionMapSequence`
- **Saqlash** [`src/db/postgres_production_map/catalog/catalog.rs:444`](../../../src/db/postgres_production_map/catalog/catalog.rs#L444) `save_apparatus_sequence_tx`
- **Tekshiruv** **ERP** [`production_map_sequence_rejects_unknown_and_wrong_apparatus_orders`:1080](../../../src/http/admin_route_tests/production_map_save_order.rs#L1080) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-005) · [Iz](../trace/queue.md#br-queue-005)
- **O‘zgarish ta’siri** [BR-QUEUE-004](../rules/queue.md#br-queue-004) Bitta o‘rinni siljitish · [BR-RUN-002](../rules/run.md#br-run-002) Rang sinovini band qilish

## BR-QUEUE-006

**Quvvat va tanaffus** — rejasiz band vaqtni hisoblash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/capacity`](../http/part-04.md#api-075) · [`PUT /v1/mobile/admin/production-maps/capacity`](../http/part-04.md#api-076) · [`POST /v1/mobile/admin/production-maps/capacity/downtime`](../http/part-04.md#api-077) · [`PUT /v1/mobile/admin/production-maps/capacity/downtime`](../http/part-04.md#api-078)
- **Shart va natija** O‘qish uchun map yoki queue read ham o‘tadi. Profil va downtime yozish AdminAccess yoki ProductionMapManage. Faol canonical uskunada vaqt oralig‘i belgilanadi.
- **Rad va istisno** Musbat bo‘lmagan boshlanish yoki oxiri boshlanishdan keyin emas → rad. Downtime ichida Start bloklanadi.
- **Ta’sir va saqlanadigan holat** mini_apparatus_downtimes reja va ijro tekshiruviga ta’sir qiladi. Rezervatsiyasiz faol ish ham hisobga olinadi.
- **ERP** [`src/http/handlers/admin/production_maps_parts/part_01.rs:34`](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L34) `production_map_capacity` · [`src/http/handlers/admin/production_maps_parts/part_01.rs:108`](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L108) `production_map_capacity_downtime` · [`src/core/production_map/capacity/service.rs:360`](../../../src/core/production_map/capacity/service.rs#L360) `normalize_downtime` · [`src/core/production_map/capacity/service.rs:15`](../../../src/core/production_map/capacity/service.rs#L15) `ensure_apparatus_execution_capacity`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:104`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L104) `adminSaveApparatusDowntime`
- **Saqlash** [`src/db/postgres_production_map/capacity/helpers.rs:51`](../../../src/db/postgres_production_map/capacity/helpers.rs#L51) `put_apparatus_downtime` · [`src/db/postgres_canonical_apparatus/projections.rs:160`](../../../src/db/postgres_canonical_apparatus/projections.rs#L160) `write_capacity` · [`src/db/postgres_production_map/capacity/helpers.rs:49`](../../../src/db/postgres_production_map/capacity/helpers.rs#L49) `put_apparatus_downtime`
- **Tekshiruv** **ERP** [`queue_start_rejects_an_apparatus_during_active_downtime`:587](../../../src/core/production_map/capacity/tests.rs#L587) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-006) · [Iz](../trace/queue.md#br-queue-006)
- **O‘zgarish ta’siri** [BR-QUEUE-007](../rules/queue.md#br-queue-007) Vaqt band qilish · [BR-RUN-001](../rules/run.md#br-run-001) Start

## BR-QUEUE-007

**Vaqt band qilish** — mos uskuna va bo‘sh vaqtni tanlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/schedule`](../http/part-07.md#api-154)
- **Shart va natija** AdminAccess yoki ProductionMapManage. 1–43200 daqiqa, musbat earliest_start_unix va 1–200 bayt kalit → marshrutga mos imkoniyatli eng yaxshi slot.
- **Rad va istisno** Mos kelmagan uskuna yoki talab, noto‘g‘ri muddat rad. Oldingi kalitda order yoki asosiy uskuna farq qilsa rad, mos bo‘lsa eski rezervatsiya. Eng erta vaqt uchun boshqa apparat tanlansa o‘sha ID saqlanadi. Dastlabki asosiy ID bilan takrorlashda shu farq ham konflikt berishi mumkin.
- **Ta’sir va saqlanadigan holat** Setup va cleanup davri, downtime va limit natijaga kiradi. Unlimited reja parallel bo‘lishi ijroda ikki Start huquqi bermaydi.
- **ERP** [`src/http/handlers/admin/production_maps_parts/part_01.rs:136`](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L136) `production_map_schedule` · [`src/core/production_map/capacity/service.rs:114`](../../../src/core/production_map/capacity/service.rs#L114) `schedule_apparatus_order` · [`src/core/production_map/capacity/service.rs:382`](../../../src/core/production_map/capacity/service.rs#L382) `normalize_schedule_request` · [`src/core/production_map/capacity/mod.rs:129`](../../../src/core/production_map/capacity/mod.rs#L129) `reserves_capacity` · [`src/core/production_map/capacity/service.rs:136`](../../../src/core/production_map/capacity/service.rs#L136) `schedule_apparatus_order` · [`src/core/production_map/capacity/service.rs:232`](../../../src/core/production_map/capacity/service.rs#L232) `schedule_apparatus_order`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:147`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L147) `adminScheduleApparatusOrder`
- **Saqlash** [`src/db/postgres_production_map/capacity/helpers.rs:102`](../../../src/db/postgres_production_map/capacity/helpers.rs#L102) `reservations` · [`src/db/postgres_production_map/capacity/helpers.rs:212`](../../../src/db/postgres_production_map/capacity/helpers.rs#L212) `put_apparatus_schedule_reservation` · [`src/db/postgres_production_map/capacity/helpers.rs:151`](../../../src/db/postgres_production_map/capacity/helpers.rs#L151) `put_apparatus_schedule_reservation` · [`src/db/postgres_production_map/capacity/helpers.rs:174`](../../../src/db/postgres_production_map/capacity/helpers.rs#L174) `put_apparatus_schedule_reservation` · [`src/db/postgres_production_map/capacity/helpers.rs:208`](../../../src/db/postgres_production_map/capacity/helpers.rs#L208) `put_apparatus_schedule_reservation`
- **Tekshiruv** **ERP** [`scheduler_respects_setup_cleanup_finite_capacity_and_idempotency`:348](../../../src/core/production_map/capacity/tests.rs#L348) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-007) · [Iz](../trace/queue.md#br-queue-007)
- **O‘zgarish ta’siri** [BR-QUEUE-002](../rules/queue.md#br-queue-002) Navbat ustuvorligi · [BR-QUEUE-008](../rules/queue.md#br-queue-008) Rezervatsiyani bekor qilish

## BR-QUEUE-008

**Rezervatsiyani bekor qilish** — reja sig‘imini bo‘shatish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/schedule/cancel`](../http/part-07.md#api-155)
- **Shart va natija** AdminAccess yoki ProductionMapManage, mavjud Planned rezervatsiya → Cancelled. Rejalashda slot qayta ishlatilishi mumkin.
- **Rad va istisno** Read granti kifoya qilmaydi. Startni bekor qilish boshqa buyruq. Noma’lum ID uchun ScheduleReservationNotFound. Holat Planned dan boshqa bo‘lsa, jumladan Cancelled bo‘lsa, ScheduleReservationLocked.
- **Ta’sir va saqlanadigan holat** Actor yangilanadi. Bo‘sh bo‘lmagan sabab oldingi matnga qo‘shiladi. Run va WIP qaytarilmaydi.
- **ERP** [`src/http/handlers/admin/production_maps_parts/part_01.rs:165`](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L165) `production_map_schedule_cancel` · [`src/core/production_map/capacity/service.rs:272`](../../../src/core/production_map/capacity/service.rs#L272) `cancel_apparatus_schedule_reservation` · [`src/core/production_map/capacity/memory_store.rs:96`](../../../src/core/production_map/capacity/memory_store.rs#L96) `cancel_apparatus_schedule_reservation`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:226`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L226) `adminScheduleApparatusOrder`
- **Saqlash** [`src/db/postgres_production_map/capacity/helpers.rs:102`](../../../src/db/postgres_production_map/capacity/helpers.rs#L102) `reservations` · [`src/db/postgres_production_map/capacity/helpers.rs:306`](../../../src/db/postgres_production_map/capacity/helpers.rs#L306) `cancel_apparatus_schedule_reservation` · [`src/db/postgres_production_map/capacity/helpers.rs:263`](../../../src/db/postgres_production_map/capacity/helpers.rs#L263) `cancel_apparatus_schedule_reservation` · [`src/db/postgres_production_map/capacity/helpers.rs:297`](../../../src/db/postgres_production_map/capacity/helpers.rs#L297) `cancel_apparatus_schedule_reservation`
- **Tekshiruv** **ERP** [`cancelled_reservation_releases_capacity`:774](../../../src/core/production_map/capacity/tests.rs#L774) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/queue.md#br-queue-008) · [Iz](../trace/queue.md#br-queue-008)
- **O‘zgarish ta’siri** [BR-QUEUE-007](../rules/queue.md#br-queue-007) Vaqt band qilish · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) Cancel Start
