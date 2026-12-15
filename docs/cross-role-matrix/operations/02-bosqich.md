# Bosqich

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Order yoki bosqichni muzlatish va xavfsiz to‘xtash](../operations/02-bosqich.md#freeze) | 32 | 1 | 3 | 28 | 0 | 0 | 1 |
| [Muzlatishni bekor qilish va qayta navbatga qo‘yish](../operations/02-bosqich.md#unfreeze) | 22 | 0 | 1 | 21 | 0 | 0 | 0 |
| [Muddatidan oldin yopish](../operations/02-bosqich.md#early) | 18 | 0 | 4 | 14 | 0 | 0 | 0 |
| [Nol chiqish bilan tugatish so‘rovi va qaror](../operations/02-bosqich.md#approve) | 22 | 2 | 0 | 20 | 0 | 0 | 2 |
| [Parallel apparatlar va umumiy bosqich](../operations/02-bosqich.md#coop) | 4 | 1 | 0 | 3 | 0 | 0 | 1 |
| [Pauzadagi ishni mos apparatga ko‘chirish](../operations/02-bosqich.md#transfer) | 17 | 0 | 2 | 15 | 0 | 0 | 0 |
| [Apparat biriktirish va olib tashlash](../operations/02-bosqich.md#machine) | 14 | 4 | 0 | 10 | 0 | 0 | 4 |
| [Worker queue va boshqa apparat kartasi](../operations/02-bosqich.md#detail) | 10 | 2 | 2 | 5 | 1 | 0 | 3 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## FREEZE

### Order yoki bosqichni muzlatish va xavfsiz to‘xtash

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminProductionMapOrderControl` · mobile_api_admin_queue_state_models_part_02.dart:166](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L166) · [`contractValid` · mobile_api_admin_queue_models_declarations_part_01.dart:312](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart#L312) · [`adminProductionMapOrderControl` · mobile_api_admin_queue_state_models_part_02.dart:168](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L168) · [`adminEarlyCloseProductionOrder` · mobile_api_admin_queue_state_models_part_02.dart:221](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L221)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:210](../../../src/http/router/mobile/admin_route_parts/production.rs#L210) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi. Operator javobi uchun queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`production_map_order_control` · order_control.rs:28](../../../src/http/handlers/admin/production_maps/order_control.rs#L28) · [`validate_freeze_request_pause` · schedule_reservation_status_for_action.rs:46](../../../src/core/production_map/queue/execution_parts/schedule_reservation_status_for_action.rs#L46) · [`preserve_freeze_work_owner` · schedule_reservation_status_for_action.rs:89](../../../src/core/production_map/queue/execution_parts/schedule_reservation_status_for_action.rs#L89) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:390](../../../src/core/production_map/queue/execution.rs#L390) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`production_map_order_control` · order_control.rs:41](../../../src/http/handlers/admin/production_maps/order_control.rs#L41) · [`request_stage_freeze` · scoped.rs:11](../../../src/core/production_map/order_control/scoped.rs#L11) · [`request_order_stop` · service.rs:110](../../../src/core/production_map/order_control/service.rs#L110) · [`queue_action_intent` · queue_action_intent.rs:36](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L36) · [`queue_action_intent` · queue_action_intent.rs:45](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L45) · [`freeze_control_update_for_action` · queue_action_intent.rs:111](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L111) · [`next_queue_state` · state.rs:134](../../../src/core/production_map/queue/state.rs#L134) · [`SQL · 0025_order_control_state` · 0025_order_control_state.sql:1](../../../migrations/postgres/0025_order_control_state.sql#L1) · [`SQL · 0162_stage_order_controls` · 0162_stage_order_controls.sql:17](../../../migrations/postgres/0162_stage_order_controls.sql#L17) · [`from_request` · queue_action_command.rs:74](../../../src/http/handlers/admin/production_maps/queue_action_command.rs#L74) · [`freeze_control_update_for_action` · queue_action_intent.rs:119](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L119)

**Yaqin testlar** · [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop` · scoped_freeze.rs:520](../../../tests/scoped_freeze.rs#L520) · [`explicit_stage_identity_never_freezes_a_different_route_occurrence` · scoped_freeze.rs:657](../../../tests/scoped_freeze.rs#L657) · [`global_freeze_of_unstarted_order_never_creates_production_work` · order_control.rs:2321](../../../src/core/production_map/tests/order_control.rs#L2321) · [`test · stage API sends an exact node and never changes scope implicitly` · stage_freeze_contract_test.dart:83](../../../../accord_mobile_v2/test/stage_freeze_contract_test.dart#L83) · [`worker_issue_freezes_bosma_without_completion_metrics_and_unfreeze_restores_validation` · order_control.rs:657](../../../src/core/production_map/tests/order_control.rs#L657) · [`frozen_order_cannot_resume_until_admin_unfreezes_it` · tests.rs:255](../../../src/core/production_map/queue_state/tests.rs#L255)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Asosiy yo‘l uch qadamli. Ish egasi A/R, so‘rovchi D/G, stop ijrochisi A/R. Ikki qadamli mustaqil muammo yuborish alohida.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-FREEZE-001](../operations/02-bosqich.md#cr-freeze-001) | A1 → D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FREEZE-002](../operations/02-bosqich.md#cr-freeze-002) | A1 → D1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-FREEZE-003](../operations/02-bosqich.md#cr-freeze-003) | A1 → G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-004](../operations/02-bosqich.md#cr-freeze-004) | A1 → G1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-005](../operations/02-bosqich.md#cr-freeze-005) | R1 → G1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-006](../operations/02-bosqich.md#cr-freeze-006) | R1 → G1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-007](../operations/02-bosqich.md#cr-freeze-007) | R1 → D1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-008](../operations/02-bosqich.md#cr-freeze-008) | R1 → D1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-009](../operations/02-bosqich.md#cr-freeze-009) | A1 → G1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-010](../operations/02-bosqich.md#cr-freeze-010) | A1 → D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-011](../operations/02-bosqich.md#cr-freeze-011) | R1 → D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-012](../operations/02-bosqich.md#cr-freeze-012) | R1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-013](../operations/02-bosqich.md#cr-freeze-013) | A1 → D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-014](../operations/02-bosqich.md#cr-freeze-014) | A1 → D1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-015](../operations/02-bosqich.md#cr-freeze-015) | A1 → D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-016](../operations/02-bosqich.md#cr-freeze-016) | A1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-017](../operations/02-bosqich.md#cr-freeze-017) | A1 → G1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-018](../operations/02-bosqich.md#cr-freeze-018) | A1 → G1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-019](../operations/02-bosqich.md#cr-freeze-019) | R1 → D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-020](../operations/02-bosqich.md#cr-freeze-020) | R1 → D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-021](../operations/02-bosqich.md#cr-freeze-021) | R1 → D1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-022](../operations/02-bosqich.md#cr-freeze-022) | R1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-023](../operations/02-bosqich.md#cr-freeze-023) | R1 → G1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-024](../operations/02-bosqich.md#cr-freeze-024) | R1 → G1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-025](../operations/02-bosqich.md#cr-freeze-025) | A1 → D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-026](../operations/02-bosqich.md#cr-freeze-026) | A1 → A1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FREEZE-027](../operations/02-bosqich.md#cr-freeze-027) | R1 → R1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FREEZE-028](../operations/02-bosqich.md#cr-freeze-028) | A1 → D1 → A1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-029](../operations/02-bosqich.md#cr-freeze-029) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-030](../operations/02-bosqich.md#cr-freeze-030) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-031](../operations/02-bosqich.md#cr-freeze-031) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FREEZE-032](../operations/02-bosqich.md#cr-freeze-032) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-FREEZE-001

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Bosqich uchun admin so‘rov yuborgan.

**When** admin#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Scope va boshqa sog‘lom bosqichlar mustaqil. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424).

#### CR-FREEZE-002

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. A2 shu uskunaga biriktirilgan o‘rinbosar.

**When** admin#1 freeze yuboradi. aparatchi#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** A1 ning ref qiymati audit uchun saqlanadi. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#freeze).

Aniq dalil — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_freeze_request_is_finalized_by_assigned_replacement_worker_safe_stop` · laminatsiya.rs:4](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L4). [Bajarildi · E01, E17](../test-coverage/runs.md).

#### CR-FREEZE-003

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-004

**aparatchi#1 → brigader#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. aparatchi#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-005

**rezka_master#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-006

**rezka_master#1 → brigader#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** brigader#1 freeze yuboradi. rezka_master#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-007

**rezka_master#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** admin#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-008

**rezka_master#1 → admin#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Maqsadli sessiya, rol, uskuna va request mos.

**When** admin#1 freeze yuboradi. rezka_master#2 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Ref tengligi shart emas. Bir xil roldagi o‘rinbosar ruxsati kod izohida ham aniq. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-009

**aparatchi#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** brigader#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-010

**aparatchi#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** admin#1 freeze yuboradi. rezka_master#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-011

**rezka_master#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** admin#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-012

**rezka_master#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Cut. Ikkala operator ham biriktirilgan, ammo target_worker_role boshqa.

**When** brigader#1 freeze yuboradi. aparatchi#1 amaldagi request_id bilan xavfsiz to‘xtaydi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Request roli mos emas. Safe stop chiqmaydi. Order hali FreezeRequested. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-013

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-014

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-015

**aparatchi#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-016

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-017

**aparatchi#1 → brigader#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-018

**aparatchi#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-019

**rezka_master#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-020

**rezka_master#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-021

**rezka_master#1 → admin#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-022

**rezka_master#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** aparatchi#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-023

**rezka_master#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#1 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-024

**rezka_master#1 → brigader#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Boshqaruvchi oldin cancel_freeze qildi, qurilmada eski so‘rov qoldi.

**When** rezka_master#2 bekor qilingan request_id bilan safe stop yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Kechikkan karta saqlangan yangi holatni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-025

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Takrorlangan apparatning boshqa occurrence identifikatori ishlatilgan.

**When** D1 aniq bo‘lmagan yoki boshqa tugunga tegishli muzlatish yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqa stage muzlatilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`explicit_stage_identity_never_freezes_a_different_route_occurrence` · scoped_freeze.rs:657](../../../tests/scoped_freeze.rs#L657). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-026

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Ishchi o‘z uchastkasida muammoni izohlaydi, admin so‘rovi yo‘q.

**When** aparatchi#1 freeze_with_issue bilan muammoni xabar qiladi.

**Then** Berilgan shartlarda ruxsat. Issue sababli stop alohida. Muammoli bosqich frozen, hodisa actor bilan. Qolgan sog‘lom bosqich saqlanadi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable` · scoped_freeze.rs:262](../../../tests/scoped_freeze.rs#L262) · [`worker_issue_freezes_bosma_without_completion_metrics_and_unfreeze_restores_validation` · order_control.rs:657](../../../src/core/production_map/tests/order_control.rs#L657).

#### CR-FREEZE-027

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Ishchi o‘z uchastkasida muammoni izohlaydi, admin so‘rovi yo‘q.

**When** rezka_master#1 freeze_with_issue bilan muammoni xabar qiladi.

**Then** Berilgan shartlarda ruxsat. Issue sababli stop alohida. Muammoli bosqich frozen, hodisa actor bilan. Qolgan sog‘lom bosqich saqlanadi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** avvalgi ish R1, stop actor R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable` · scoped_freeze.rs:262](../../../tests/scoped_freeze.rs#L262) · [`worker_issue_freezes_bosma_without_completion_metrics_and_unfreeze_restores_validation` · order_control.rs:657](../../../src/core/production_map/tests/order_control.rs#L657).

#### CR-FREEZE-028

**aparatchi#1 → admin#1 → aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Ikki stage ishlayapti, bitta global so‘rov.

**When** D1 global freeze qiladi, A1 ikkala stage’ni navbat bilan to‘xtatadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir stage javobi yetarli emas. Active ishda FreezeRequested. Oxirgi kerakli stopdan so‘ng Frozen. Asl operator session va batchda, to‘xtatuvchi eventda. Boshqa stage faqat umumiy muzlatish doirasida to‘xtaydi. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi ish A1, stop actor A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop` · scoped_freeze.rs:520](../../../tests/scoped_freeze.rs#L520). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-029

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** aparatchi#2 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa aparatchi#2, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** shart bajarilsa avvalgi ish A1, stop actor A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-030

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** aparatchi#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** rezka_master#1 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa rezka_master#1, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa avvalgi ish A1, stop actor R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-031

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** aparatchi#1 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa aparatchi#1, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa avvalgi ish R1, stop actor A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FREEZE-032

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q6](../open-questions/README.md#q6)

**Given** rezka_master#1 ishni boshlagan. Buyurtma yoki aniq stage uchun muzlatish so‘raladi. Faol Cut. Boshqaruvchidan request kelmagan. O‘rinbosar ham shu apparatga biriktirilgan.

**When** rezka_master#2 izoh va freeze_with_issue bilan xavfsiz to‘xtash yuboradi.

**Then** Biznes qarori ochiq (Q6). Tekshiriladigan kod natijasi — Muammo bo‘yicha to‘xtashda request_id berilmaydi. So‘rov bilan safe stopning rol tekshiruvi bu yerga aynan ko‘chmaydi. Yaroqli holat va majburiy metrikalar bo‘lsa hodisa rezka_master#2, ishdan olingan owner va hisobni alohida tekshirish kerak. Noto‘g‘ri sabab yoki request_id bo‘lsa yozuv yo‘q. Boshqaruvchi muzlatishni yechadi. Resurs talab qilinsa qayta olinadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** shart bajarilsa avvalgi ish R1, stop actor R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q6. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#freeze).

Yaqin test — [`assigned_replacement_worker_can_freeze_without_taking_work_ownership` · order_control.rs:431](../../../src/core/production_map/tests/order_control.rs#L431) · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## UNFREEZE

### Muzlatishni bekor qilish va qayta navbatga qo‘yish

**Flutter va state** · [`_showOrderActions` · production_orders_state.dart:2753](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2753) · [`_showOrderActions` · production_orders_state.dart:2919](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2919) · [`_runOrderControlAction` · production_orders_state.dart:3035](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L3035) · [`adminProductionMapOrderControl` · mobile_api_admin_queue_state_models_part_02.dart:166](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L166) · [`adminProductionMapOrderControl` · mobile_api_admin_queue_state_models_part_02.dart:168](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L168) · [`adminEarlyCloseProductionOrder` · mobile_api_admin_queue_state_models_part_02.dart:221](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L221)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:210](../../../src/http/router/mobile/admin_route_parts/production.rs#L210)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi.

**ERP, domen va saqlash** · [`production_map_order_control` · order_control.rs:49](../../../src/http/handlers/admin/production_maps/order_control.rs#L49) · [`allowed_actions_for_control` · policy.rs:40](../../../src/core/production_map/queue/policy.rs#L40) · [`production_map_order_control` · order_control.rs:60](../../../src/http/handlers/admin/production_maps/order_control.rs#L60) · [`cancel_stage_freeze_request` · scoped.rs:122](../../../src/core/production_map/order_control/scoped.rs#L122) · [`cancel_order_freeze_request` · service.rs:266](../../../src/core/production_map/order_control/service.rs#L266) · [`restore_frozen_queue_after_unfreeze` · required_existing_order_id.rs:345](../../../src/core/production_map/order_control/service_parts/required_existing_order_id.rs#L345) · [`validate_freeze_transition` · save_order_control_state_tx.rs:136](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L136)

**Yaqin testlar** · [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061) · [`cancelled_freeze_request_rejects_a_late_card_pause` · order_control.rs:984](../../../src/core/production_map/tests/order_control.rs#L984) · [`unfreeze_recovers_control_only_refreeze_after_order_was_requeued` · order_control.rs:1245](../../../src/core/production_map/tests/order_control.rs#L1245)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Oddiy Resume](../operations/01-sessiya.md#resume)

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-UNFREEZE-001](../operations/02-bosqich.md#cr-unfreeze-001) | D1 → D1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNFREEZE-002](../operations/02-bosqich.md#cr-unfreeze-002) | G1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-003](../operations/02-bosqich.md#cr-unfreeze-003) | D1 → D2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-004](../operations/02-bosqich.md#cr-unfreeze-004) | G1 → G2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-005](../operations/02-bosqich.md#cr-unfreeze-005) | D1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-006](../operations/02-bosqich.md#cr-unfreeze-006) | G1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-007](../operations/02-bosqich.md#cr-unfreeze-007) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-008](../operations/02-bosqich.md#cr-unfreeze-008) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-009](../operations/02-bosqich.md#cr-unfreeze-009) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-010](../operations/02-bosqich.md#cr-unfreeze-010) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-011](../operations/02-bosqich.md#cr-unfreeze-011) | A1 → D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-012](../operations/02-bosqich.md#cr-unfreeze-012) | A1 → D1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-013](../operations/02-bosqich.md#cr-unfreeze-013) | A1 → D1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-014](../operations/02-bosqich.md#cr-unfreeze-014) | A1 → G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-015](../operations/02-bosqich.md#cr-unfreeze-015) | A1 → G1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-016](../operations/02-bosqich.md#cr-unfreeze-016) | A1 → G1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-017](../operations/02-bosqich.md#cr-unfreeze-017) | R1 → D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-018](../operations/02-bosqich.md#cr-unfreeze-018) | R1 → D1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-019](../operations/02-bosqich.md#cr-unfreeze-019) | R1 → D1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-020](../operations/02-bosqich.md#cr-unfreeze-020) | R1 → G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-021](../operations/02-bosqich.md#cr-unfreeze-021) | R1 → G1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNFREEZE-022](../operations/02-bosqich.md#cr-unfreeze-022) | R1 → G1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-UNFREEZE-001

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Global va stage hold birga bo‘lgan.

**When** admin#1 unfreeze qiladi.

**Then** Berilgan shartlarda ruxsat. Bitta holdni yechish boshqasini ochmaydi. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424).

#### CR-UNFREEZE-002

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** brigader#1 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-003

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** admin#2 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-004

**brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** brigader#2 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-005

**admin#1 → brigader#1** · P0 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** brigader#1 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-006

**brigader#1 → admin#1** · P0 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Aniq mos doira, amaldagi holat va mavjud order.

**When** admin#1 unfreeze qiladi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Boshqaruvchi roli qayta tekshiriladi, so‘rov muallifi bo‘lish alohida talab emas. Maqsadli hold yechiladi. Tegishli navbat oxiriga qaytishi mumkin. Boshqa global yoki lokal hold saqlanadi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-007

**admin#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** aparatchi#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-008

**admin#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** admin#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** rezka_master#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-009

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** aparatchi#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-010

**brigader#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** brigader#1 so‘rovi bilan order yoki stage muzlagan. Operator o‘z ishini o‘zi ochmoqchi.

**When** rezka_master#1 unfreeze qiladi.

**Then** Standart operatorning order-control vakolati yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` · scoped_freeze.rs:424](../../../tests/scoped_freeze.rs#L424) · [`global_cancel_after_one_safe_stop_restores_only_stopped_work` · scoped_freeze.rs:585](../../../tests/scoped_freeze.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-011

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-012

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. aparatchi#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-013

**aparatchi#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-014

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-015

**aparatchi#1 → brigader#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. aparatchi#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-016

**aparatchi#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-017

**rezka_master#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-018

**rezka_master#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-019

**rezka_master#1 → admin#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, admin#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** admin#1 holdni yechadi. rezka_master#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-020

**rezka_master#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. aparatchi#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-021

**rezka_master#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. rezka_master#1 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNFREEZE-022

**rezka_master#1 → brigader#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 so‘rovi bilan order yoki stage muzlagan. Birinchi operator muzlatilgan, brigader#1 yechgan. Oxirgi actor mos biriktirishga ega.

**When** brigader#1 holdni yechadi. rezka_master#2 resurs talabini bajarib davom etadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qolip qaytarilgan bo‘lsa eski checkout o‘tmaydi. Aktivlik hozirgi actor bilan. Unfreeze o‘zi output ham, oddiy re_pause checkpoint ham yaratmaydi. Resurslarni qayta tekshirib Resume. Pending + requeued_session bo‘lsa Start bilan almashtirilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unfreeze).

Yaqin test — [`fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` · order_control.rs:1994](../../../src/core/production_map/tests/order_control.rs#L1994) · [`already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` · order_control.rs:1061](../../../src/core/production_map/tests/order_control.rs#L1061). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## EARLY

### Muddatidan oldin yopish

**Flutter va state** · [`_showOrderActions` · production_orders_state.dart:2831](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2831) · [`_showOrderActions` · production_orders_state.dart:2841](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2841) · [`adminEarlyCloseProductionOrder` · mobile_api_admin_queue_state_models_part_02.dart:208](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L208) · [`adminProductionMapOrderControl` · mobile_api_admin_queue_state_models_part_02.dart:168](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L168) · [`adminEarlyCloseProductionOrder` · mobile_api_admin_queue_state_models_part_02.dart:221](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L221)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/order-control`

**Router** · [`production_routes` · production.rs:210](../../../src/http/router/mobile/admin_route_parts/production.rs#L210)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi.

**ERP, domen va saqlash** · [`production_map_order_control` · order_control.rs:82](../../../src/http/handlers/admin/production_maps/order_control.rs#L82) · [`production_map_order_control` · order_control.rs:83](../../../src/http/handlers/admin/production_maps/order_control.rs#L83) · [`request_order_early_close` · service.rs:43](../../../src/core/production_map/order_control/service.rs#L43) · [`transition_order_control` · service.rs:304](../../../src/core/production_map/order_control/service.rs#L304) · [`apply_early_close_tx` · save_order_control_state_tx.rs:103](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L103)

**Yaqin testlar** · [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64) · [`early_close_frozen_and_paused_orders_preserves_original_events` · order_control.rs:114](../../../src/core/production_map/tests/order_control.rs#L114) · [`early_close_upgrades_pending_freeze_and_requires_comment` · order_control.rs:136](../../../src/core/production_map/tests/order_control.rs#L136) · [`postgres_early_close_is_atomic_durable_and_immutable` · postgres_tests.rs:7](../../../src/db/postgres_production_map/order_control/postgres_tests.rs#L7)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Order yoki bosqichni muzlatish va xavfsiz to‘xtash](../operations/02-bosqich.md#freeze)

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-EARLY-001](../operations/02-bosqich.md#cr-early-001) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-002](../operations/02-bosqich.md#cr-early-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-003](../operations/02-bosqich.md#cr-early-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-004](../operations/02-bosqich.md#cr-early-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-005](../operations/02-bosqich.md#cr-early-005) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-006](../operations/02-bosqich.md#cr-early-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-007](../operations/02-bosqich.md#cr-early-007) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-008](../operations/02-bosqich.md#cr-early-008) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-009](../operations/02-bosqich.md#cr-early-009) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-010](../operations/02-bosqich.md#cr-early-010) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-011](../operations/02-bosqich.md#cr-early-011) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-012](../operations/02-bosqich.md#cr-early-012) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-013](../operations/02-bosqich.md#cr-early-013) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-014](../operations/02-bosqich.md#cr-early-014) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EARLY-015](../operations/02-bosqich.md#cr-early-015) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EARLY-016](../operations/02-bosqich.md#cr-early-016) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EARLY-017](../operations/02-bosqich.md#cr-early-017) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EARLY-018](../operations/02-bosqich.md#cr-early-018) | R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-EARLY-001

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-002

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** admin#2 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. Faol session yo‘qligi yoki oldingi pending freeze hisobga olinadi.

**When** brigader#2 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yakun holati joriy ishga bog‘liq. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-007

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-008

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-009

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** admin#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-010

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Operator oxirgi rulonni tugatishi kerak.

**When** brigader#1 izoh bilan early_close qiladi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Oddiy yopish bilan almashtirilmaydi. Boshlanmagan ish darhol arxivga o‘tadi. Faol ishda xavfsiz stop kutiladi. Avvalgi WIP va tarix saqlanadi. Final closure’dan so‘ng oddiy Resume yoki accidental Reopen orqali qaytarilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-011

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** aparatchi#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-012

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** rezka_master#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-013

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** aparatchi#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-014

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 ishlagan yoki ochgan buyurtma hali tugamagan. A yoki R majburiy yopish so‘raydi.

**When** rezka_master#1 izoh bilan early_close qiladi.

**Then** Boshqaruv ruxsati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_unstarted_order_is_immediate_archived_and_not_deletable` · order_control.rs:13](../../../src/core/production_map/tests/order_control.rs#L13) · [`early_close_waits_for_last_roll_and_preserves_history_and_output` · order_control.rs:64](../../../src/core/production_map/tests/order_control.rs#L64). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EARLY-015

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** admin#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_upgrades_pending_freeze_and_requires_comment` · order_control.rs:136](../../../src/core/production_map/tests/order_control.rs#L136).

#### CR-EARLY-016

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** brigader#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_upgrades_pending_freeze_and_requires_comment` · order_control.rs:136](../../../src/core/production_map/tests/order_control.rs#L136).

#### CR-EARLY-017

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** admin#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_upgrades_pending_freeze_and_requires_comment` · order_control.rs:136](../../../src/core/production_map/tests/order_control.rs#L136).

#### CR-EARLY-018

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ishlagan yoki ochgan buyurtma hali tugamagan. Izoh bo‘sh yoki uzunligi chegaradan tashqari.

**When** brigader#1 yaroqsiz izohli early_close yuboradi.

**Then** Oldingi request saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#early).

Yaqin test — [`early_close_upgrades_pending_freeze_and_requires_comment` · order_control.rs:136](../../../src/core/production_map/tests/order_control.rs#L136).


## APPROVE

### Nol chiqish bilan tugatish so‘rovi va qaror

**Flutter va state** · [`_refreshWorkerCompletionRequestDecisions` · live_state.dart:1346](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L1346) · [`_refreshCompletionRequests` · live_state.dart:1429](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L1429) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:183](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L183) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:258](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L258) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:289](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L289)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/completion-requests` · `POST /v1/mobile/admin/production-maps/completion-requests/decision` · `GET /v1/mobile/admin/production-maps/completion-request-decisions`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:162](../../../src/http/router/mobile/admin_route_parts/production.rs#L162) · [`production_routes` · production.rs:166](../../../src/http/router/mobile/admin_route_parts/production.rs#L166) · [`production_routes` · production.rs:170](../../../src/http/router/mobile/admin_route_parts/production.rs#L170)

**Ruxsat** · So‘rov queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan. Qaror uchun AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi.

**ERP, domen va saqlash** · [`plan_queue_action` · queue_action_plan.rs:99](../../../src/http/handlers/admin/production_maps/queue_action_plan.rs#L99) · [`decide_completion_request` · service_completion.rs:179](../../../src/core/production_map/progress_session/service_completion.rs#L179) · [`decide_completion_request` · service_completion.rs:224](../../../src/core/production_map/progress_session/service_completion.rs#L224) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`request_completion_with_issue` · service_completion.rs:13](../../../src/core/production_map/progress_session/service_completion.rs#L13) · [`request_completion_with_issue` · service_completion.rs:72](../../../src/core/production_map/progress_session/service_completion.rs#L72) · [`production_map_completion_requests` · send_production_map_live_message.rs:65](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L65) · [`production_map_completion_request_decision` · send_production_map_live_message.rs:94](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L94) · [`production_map_completion_request_decisions` · send_production_map_live_message.rs:160](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L160) · [`decide_completion_request` · service_completion.rs:143](../../../src/core/production_map/progress_session/service_completion.rs#L143) · [`load_completion_requests` · requests.rs:57](../../../src/db/postgres_production_map/completion/requests.rs#L57) · [`resolve_completion_request_decision` · requests.rs:213](../../../src/db/postgres_production_map/completion/requests.rs#L213) · [`resolve_completion_request_decision` · requests.rs:296](../../../src/db/postgres_production_map/completion/requests.rs#L296)

**Yaqin testlar** · [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246) · [`admin_rejects_zero_output_completion_request_and_notifies_worker` · completion_rejections.rs:4](../../../src/http/admin_route_tests/completion_rejections.rs#L4) · [`approved_zero_output_closes_only_its_execution_without_a_production_report` · stage_execution_tests.rs:92](../../../src/core/production_map/stage_execution_tests.rs#L92)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Complete va yakuniy hisobot](../operations/01-sessiya.md#finish)

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-APPROVE-001](../operations/02-bosqich.md#cr-approve-001) | A1 → D1 | CONDITIONAL | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-APPROVE-002](../operations/02-bosqich.md#cr-approve-002) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-003](../operations/02-bosqich.md#cr-approve-003) | R1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-004](../operations/02-bosqich.md#cr-approve-004) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-005](../operations/02-bosqich.md#cr-approve-005) | A1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-APPROVE-006](../operations/02-bosqich.md#cr-approve-006) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-007](../operations/02-bosqich.md#cr-approve-007) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-008](../operations/02-bosqich.md#cr-approve-008) | R1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-009](../operations/02-bosqich.md#cr-approve-009) | A1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-010](../operations/02-bosqich.md#cr-approve-010) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-011](../operations/02-bosqich.md#cr-approve-011) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-012](../operations/02-bosqich.md#cr-approve-012) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-013](../operations/02-bosqich.md#cr-approve-013) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-014](../operations/02-bosqich.md#cr-approve-014) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-015](../operations/02-bosqich.md#cr-approve-015) | A1 → D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-016](../operations/02-bosqich.md#cr-approve-016) | A1 → D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-017](../operations/02-bosqich.md#cr-approve-017) | A1 → G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-018](../operations/02-bosqich.md#cr-approve-018) | A1 → G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-019](../operations/02-bosqich.md#cr-approve-019) | R1 → D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-020](../operations/02-bosqich.md#cr-approve-020) | R1 → D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-021](../operations/02-bosqich.md#cr-approve-021) | R1 → G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-APPROVE-022](../operations/02-bosqich.md#cr-approve-022) | R1 → G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-APPROVE-001

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. So‘rov ochiq va ish in_progress.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. admin#1 pending event bo‘yicha approved qarorini beradi.

**Then** Berilgan shartlarda ruxsat. Kirish va tasdiq alohida tekshiriladi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#approve).

Aniq dalil — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-APPROVE-002

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Aktiv ish va yaroqli so‘rov.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. admin#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqaruvchi actor alohida saqlanadi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-003

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Aktiv ish va yaroqli so‘rov.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. brigader#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqaruvchi actor alohida saqlanadi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-004

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Aktiv ish va yaroqli so‘rov.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. brigader#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Boshqaruvchi actor alohida saqlanadi. Oddiy output o‘rniga so‘rov. Tasdiqda holat yakunlanadi, mos materiallar yopiladi. worker_ref va decided_by_ref alohida. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-005

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Admin rad etishni tanlagan.

**When** Admin D1 A1 so‘rovini rad qiladi.

**Then** Qaror rejected. So‘rov rad etilgan, ish davom etadi, yangi output yaratilmaydi va javob A1 ga ko‘rinadi. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#approve).

Aniq dalil — [`admin_rejects_zero_output_completion_request_and_notifies_worker` · completion_rejections.rs:4](../../../src/http/admin_route_tests/completion_rejections.rs#L4). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-APPROVE-006

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Rad qarori beriladi.

**When** brigader#1 so‘rovga rejected qarori beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Rejection yozuvi worker_ref bo‘yicha ketadi. Ish in_progress qoladi. Qabul qiluvchini hamkasb bilan almashtirmaslik kerak. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-007

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Rad qarori beriladi.

**When** admin#1 so‘rovga rejected qarori beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Rejection yozuvi worker_ref bo‘yicha ketadi. Ish in_progress qoladi. Qabul qiluvchini hamkasb bilan almashtirmaslik kerak. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-008

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Rad qarori beriladi.

**When** brigader#1 so‘rovga rejected qarori beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Rejection yozuvi worker_ref bo‘yicha ketadi. Ish in_progress qoladi. Qabul qiluvchini hamkasb bilan almashtirmaslik kerak. Qaror asl so‘rovchi ref bo‘yicha olinadi. Ikkinchi qaror oldingi yozuvni takrorlamasligi tekshiriladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-009

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. aparatchi#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-010

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. aparatchi#2 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-011

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** aparatchi#1 tushuntirish bilan Complete yuboradi. rezka_master#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-012

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. aparatchi#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-013

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. rezka_master#1 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-014

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Operator o‘zi yoki hamkasbi so‘roviga qaror bermoqchi.

**When** rezka_master#1 tushuntirish bilan Complete yuboradi. rezka_master#2 pending event bo‘yicha approved qarorini beradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Qaror uchun manage/admin kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-015

**aparatchi#1 → admin#1 → admin#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-016

**aparatchi#1 → admin#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-017

**aparatchi#1 → brigader#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-018

**aparatchi#1 → brigader#1 → brigader#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-019

**rezka_master#1 → admin#1 → admin#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-020

**rezka_master#1 → admin#1 → brigader#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-021

**rezka_master#1 → brigader#1 → admin#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** admin#1 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-APPROVE-022

**rezka_master#1 → brigader#1 → brigader#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishlayapti. Yakuniy o‘lchov yetishmaydi yoki nol. Izoh bor. Bir boshqaruvchi tasdiqlab ulgurdi, ikkinchi profil avvalgi kartani ko‘rmoqda.

**When** brigader#2 tugagan so‘rovga qarama-qarshi qaror yuboradi.

**Then** Pending va in_progress shartlari endi mavjud emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/completion-requests/decision`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#approve).

Yaqin test — [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## COOP

### Parallel apparatlar va umumiy bosqich

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3202](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3202) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`allows` · mobile_api_admin_queue_models_declarations_part_01.dart:274](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart#L274) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`stage_work_statuses_projected` · stage_execution.rs:196](../../../src/core/production_map/stage_execution.rs#L196) · [`stage_work_statuses_projected` · stage_execution.rs:392](../../../src/core/production_map/stage_execution.rs#L392) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`work_control_projected` · stage_execution.rs:127](../../../src/core/production_map/stage_execution.rs#L127) · [`work_lifecycle` · stage_execution.rs:407](../../../src/core/production_map/stage_execution.rs#L407) · [`stamp_report_tx` · stage_execution.rs:110](../../../src/db/postgres_production_map/stage_execution.rs#L110)

**Yaqin testlar** · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157) · [`cooperative_late_source_close_reuses_both_manual_reports_without_extra_output` · cooperative_flow.rs:197](../../../src/core/production_map/tests/cooperative_flow.rs#L197) · [`shared_closure_hides_unused_alternative_without_faking_history_including_legacy` · cooperative_visibility.rs:46](../../../src/core/production_map/tests/cooperative_visibility.rs#L46) · [`first_finisher_report_does_not_close_an_active_peer` · stage_execution_tests.rs:80](../../../src/core/production_map/stage_execution_tests.rs#L80) · [`late_upstream_closing_requests_only_missing_reports` · stage_execution_tests.rs:114](../../../src/core/production_map/stage_execution_tests.rs#L114) · [`waiting_or_in_use_input_prevents_whole_stage_completion` · stage_execution_tests.rs:151](../../../src/core/production_map/stage_execution_tests.rs#L151) · [`new_work_invalidates_older_report_but_does_not_erase_it` · stage_execution_tests.rs:188](../../../src/core/production_map/stage_execution_tests.rs#L188) · [`test · late upstream closing prompts only an unreported completed execution` · stage_work_control_test.dart:5](../../../../accord_mobile_v2/test/stage_work_control_test.dart#L5) · [`action` · cooperative_flow.rs:22](../../../src/core/production_map/tests/cooperative_flow.rs#L22)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-COOP-001](../operations/02-bosqich.md#cr-coop-001) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-COOP-002](../operations/02-bosqich.md#cr-coop-002) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-COOP-003](../operations/02-bosqich.md#cr-coop-003) | A1 → A2 → A3 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-COOP-004](../operations/02-bosqich.md#cr-coop-004) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-COOP-001

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. Ikki ref apparat ID bo‘yicha alohida.

**When** aparatchi#1 o‘z mahalliy hisobotini yopadi. Keyin aparatchi#2 o‘z apparatida Complete qiladi.

**Then** Birinchi yopilganda InProgress qolishi tekshirilgan. Bitta local report butun stage’ni yopmaydi. Oxirgi talab bajarilgandagina umumiy yakun. Tarixda haqiqiy ishtirokchilar qoladi. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** har bir mahalliy hisobotning o‘z muallifi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#coop).

Aniq dalil — [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-COOP-002

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q7](../open-questions/README.md#q7)

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. Bitta ref ikki uskunaga biriktirilgan, ikkala alohida chiqish mavjud.

**When** aparatchi#1 o‘z mahalliy hisobotini yopadi. Keyin aparatchi#1 o‘z apparatida Complete qiladi.

**Then** Biznes qarori ochiq (Q7). Tekshiriladigan kod natijasi — Hisobot mezoni stage va apparat. Bitta shaxsning parallel bandligi uchun alohida shart tasdiqlanmagan. Bitta local report butun stage’ni yopmaydi. Oxirgi talab bajarilgandagina umumiy yakun. Tarixda haqiqiy ishtirokchilar qoladi. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa har bir mahalliy hisobotning o‘z muallifi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q7. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#coop).

Yaqin test — [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157) · [`cooperative_late_source_close_reuses_both_manual_reports_without_extra_output` · cooperative_flow.rs:197](../../../src/core/production_map/tests/cooperative_flow.rs#L197). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-COOP-003

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. A1 va A2 ikkala hisobotni bergan. Yuqori bosqich hamon ochiq.

**When** aparatchi#3 manbani keyin yopadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yuqori manba tugaguncha umumiy yakun kutiladi. Mavjud hisobotlar qayta ishlatiladi. Yetishmagan apparatga so‘rov qoladi. Qo‘shimcha output yo‘q. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A3 · **Avval** sessiya A1 · **Keyin** shart bajarilsa har bir mahalliy hisobotning o‘z muallifi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#coop).

Yaqin test — [`cooperative_late_source_close_reuses_both_manual_reports_without_extra_output` · cooperative_flow.rs:197](../../../src/core/production_map/tests/cooperative_flow.rs#L197) · [`cooperative_late_source_close_prompts_only_missing_machine_report` · cooperative_flow.rs:244](../../../src/core/production_map/tests/cooperative_flow.rs#L244). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-COOP-004

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** Har xil ikki laminatsiya apparati bir stage ichida haqiqiy ish boshlagan. Har biri alohida kirishni olgan. A1 va A2 ikkala hisobotni bergan. Yuqori bosqich hamon ochiq.

**When** aparatchi#1 manbani keyin yopadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Yuqori manba tugaguncha umumiy yakun kutiladi. Mavjud hisobotlar qayta ishlatiladi. Yetishmagan apparatga so‘rov qoladi. Qo‘shimcha output yo‘q. Ishlatilmagan alternativa uchun soxta output yoki worker yaratilmaydi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa har bir mahalliy hisobotning o‘z muallifi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#coop).

Yaqin test — [`cooperative_late_source_close_reuses_both_manual_reports_without_extra_output` · cooperative_flow.rs:197](../../../src/core/production_map/tests/cooperative_flow.rs#L197) · [`cooperative_late_source_close_prompts_only_missing_machine_report` · cooperative_flow.rs:244](../../../src/core/production_map/tests/cooperative_flow.rs#L244). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TRANSFER

### Pauzadagi ishni mos apparatga ko‘chirish

**Flutter va state** · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminTransferProductionMapOrder` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:304](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L304)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:126](../../../src/http/router/mobile/admin_route_parts/production.rs#L126) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi.

**ERP, domen va saqlash** · [`production_map_apparatus_transfer` · move_run.rs:30](../../../src/http/handlers/admin/production_maps/move_run.rs#L30) · [`transfer_apparatus_order` · service.rs:111](../../../src/core/production_map/transfer/service.rs#L111) · [`transfer_apparatus_order` · service.rs:139](../../../src/core/production_map/transfer/service.rs#L139) · [`transfer_record_matches_request` · service.rs:454](../../../src/core/production_map/transfer/service.rs#L454) · [`build_resumed_progress` · build_resumed_progress.rs:293](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L293) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`transfer_apparatus_order` · service.rs:14](../../../src/core/production_map/transfer/service.rs#L14) · [`transfer_apparatus_order` · service.rs:97](../../../src/core/production_map/transfer/service.rs#L97) · [`commit_apparatus_transfer` · helpers.rs:85](../../../src/db/postgres_production_map/transfer/helpers.rs#L85) · [`lock_transfer_rows` · helpers.rs:373](../../../src/db/postgres_production_map/transfer/helpers.rs#L373)

**Yaqin testlar** · [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059) · [`apparatus_transfer_preserves_parent_wip_lineage` · service_flow.rs:1162](../../../src/core/production_map/tests/service_flow.rs#L1162) · [`paused_order_transfer_route_moves_state_and_is_idempotent` · batch_move_advanced.rs:253](../../../src/http/admin_route_tests/batch_move_advanced.rs#L253) · [`postgres_requeued_transfer_rechecks_session_and_preserves_pending` · tests.rs:119](../../../src/db/postgres_production_map/transfer/tests.rs#L119)

**Yozma asos** · [`wip-route-continuity` · wip-route-continuity.md:3](../../../docs/wip-route-continuity.md#L3)

**Bog‘liq qadam** · [Oddiy Resume](../operations/01-sessiya.md#resume)

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TRANSFER-001](../operations/02-bosqich.md#cr-transfer-001) | A1 → D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-002](../operations/02-bosqich.md#cr-transfer-002) | A1 → G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-003](../operations/02-bosqich.md#cr-transfer-003) | A1 → D1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-004](../operations/02-bosqich.md#cr-transfer-004) | A1 → G1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-005](../operations/02-bosqich.md#cr-transfer-005) | A1 → D1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-006](../operations/02-bosqich.md#cr-transfer-006) | A1 → G1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-007](../operations/02-bosqich.md#cr-transfer-007) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSFER-008](../operations/02-bosqich.md#cr-transfer-008) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSFER-009](../operations/02-bosqich.md#cr-transfer-009) | A1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-010](../operations/02-bosqich.md#cr-transfer-010) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-011](../operations/02-bosqich.md#cr-transfer-011) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-012](../operations/02-bosqich.md#cr-transfer-012) | R1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-013](../operations/02-bosqich.md#cr-transfer-013) | R1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-014](../operations/02-bosqich.md#cr-transfer-014) | A1 → D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-015](../operations/02-bosqich.md#cr-transfer-015) | R1 → D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-016](../operations/02-bosqich.md#cr-transfer-016) | A1 → G1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSFER-017](../operations/02-bosqich.md#cr-transfer-017) | R1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TRANSFER-001

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#1 ham biriktirilgan.

**When** admin#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#1 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#1, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-002

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#1 ham biriktirilgan.

**When** brigader#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#1 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#1, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-003

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#2 ham biriktirilgan.

**When** admin#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#2 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#2, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-004

**aparatchi#1 → brigader#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Maqsad uskunaga aparatchi#2 ham biriktirilgan.

**When** brigader#1 transfer_id, from va to bilan ko‘chiradi. aparatchi#2 yangi uskunada davom ettiradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Transfer va Resume ikki alohida commit. Map, queue, session va manba bog‘lanishi birga yangilanadi. Ko‘chiruvchi operator bo‘lib qolmaydi. Resume egasi aparatchi#2, eski lineage saqlanadi. Eski uskuna bilan davom etish rad. Takroriy transfer_id faqat bir xil parametrlarda qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** Resume muvaffaqiyatli bo‘lsa A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-005

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. A2 faqat manbaga biriktirilgan.

**When** admin#1 ko‘chirgandan keyin A2 yangi uskunada Resume so‘raydi.

**Then** Transferning o‘zi saqlanadi, A2 ning keyingi Resume urinishigina rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** ko‘chirish saqlangan, yangi apparatda ish qayta boshlanmagan.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-006

**aparatchi#1 → brigader#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. A2 faqat manbaga biriktirilgan.

**When** brigader#1 ko‘chirgandan keyin A2 yangi uskunada Resume so‘raydi.

**Then** Transferning o‘zi saqlanadi, A2 ning keyingi Resume urinishigina rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** ko‘chirish saqlangan, yangi apparatda ish qayta boshlanmagan.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-007

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Manba active yoki Frozen, yangi manzilda ziddiyat bor yoki uskunalar mos emas.

**When** admin#1 transferni so‘raydi.

**Then** Transferning o‘zi rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059).

#### CR-TRANSFER-008

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Manba active yoki Frozen, yangi manzilda ziddiyat bor yoki uskunalar mos emas.

**When** brigader#1 transferni so‘raydi.

**Then** Transferning o‘zi rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059).

#### CR-TRANSFER-009

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Oddiy operator transfer qilishga urinadi.

**When** aparatchi#1 apparatni ko‘chirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Queue manage yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-010

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Oddiy operator transfer qilishga urinadi.

**When** aparatchi#2 apparatni ko‘chirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Queue manage yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-011

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Oddiy operator transfer qilishga urinadi.

**When** rezka_master#1 apparatni ko‘chirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Queue manage yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-012

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Cut’dan bosma apparatiga ko‘chirish so‘ralgan.

**When** admin#1 texnologiyasi boshqa uskunaga o‘tkazmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bosma moslik tekshiruviga zid. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-013

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Cut’dan bosma apparatiga ko‘chirish so‘ralgan.

**When** brigader#1 texnologiyasi boshqa uskunaga o‘tkazmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bosma moslik tekshiruviga zid. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-014

**aparatchi#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** admin#1 aparatchi#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. rezka_master#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-015

**rezka_master#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** admin#1 rezka_master#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. aparatchi#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya R1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-016

**aparatchi#1 → brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** brigader#1 aparatchi#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. rezka_master#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya A1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSFER-017

**rezka_master#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ishlayotgan manba va mo‘ljallangan apparat bor. Oddiy ko‘chirish uchun paused va mos texnologiya kerak. Bosma bilan Cut orasida transfer.

**When** brigader#1 rezka_master#1 ishlagan bosqichni boshqa turdagi uskunaga ko‘chirishni so‘raydi. aparatchi#1 u yerda davom ettirmoqchi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Bir xil buyurtma boshqa texnologiyani mos uskuna qilib qo‘ymaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** sessiya R1 · **Keyin** transfer rad, eski bosqich va bandlik saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/apparatus-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transfer).

Yaqin test — [`paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` · service_flow.rs:867](../../../src/core/production_map/tests/service_flow.rs#L867) · [`apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` · service_flow.rs:1059](../../../src/core/production_map/tests/service_flow.rs#L1059). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## MACHINE

### Apparat biriktirish va olib tashlash

**Flutter va state** · [`role_routes` · role_routes.dart:3](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L3) · [`rezkaMasterAssignWorker` · mobile_api_rezka_master.dart:41](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L41) · [`_saveWorkerApparatus` · admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:189](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L189) · [`adminRoleAssignments` · mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L32) · [`adminUpsertRoleAssignment` · mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart:401](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L401) · [`rezkaMasterSavePrintSide` · mobile_api_rezka_master.dart:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L21) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)

**Amal va bog‘liq API yo‘llari** · `PUT /v1/mobile/admin/role-assignments` · `GET /v1/mobile/rezka-master/workers` · `PUT /v1/mobile/rezka-master/workers` · `GET /v1/mobile/admin/production-maps/sequence`

**Router** · [`catalog_routes` · catalog.rs:5](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L5) · [`routes` · rezka_master.rs:18](../../../src/http/router/mobile/rezka_master.rs#L18) · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138)

**Ruxsat** · R uchun rezka.master.access, maxsus workers yo‘li. G uchun BrigaderAccess va rol/target cheklovi, D uchun RoleCapabilityManage.

**ERP, domen va saqlash** · [`role_assignments` · roles.rs:89](../../../src/http/handlers/admin/system/roles.rs#L89) · [`upsert_role_assignment` · roles.rs:62](../../../src/core/admin/service/roles.rs#L62) · [`normalize_role_assignment` · normalize.rs:64](../../../src/core/authz/normalize.rs#L64) · [`assign_worker` · rezka_master.rs:265](../../../src/http/handlers/admin/rezka_master.rs#L265) · [`assign_worker` · rezka_master.rs:278](../../../src/http/handlers/admin/rezka_master.rs#L278) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`show_all_worker_apparatus` · app.rs:160](../../../src/app.rs#L160) · [`principal_assigned_apparatus` · roles.rs:193](../../../src/core/admin/service/roles.rs#L193) · [`principal_assignment` · roles.rs:273](../../../src/core/admin/service/roles.rs#L273) · [`assign_worker` · rezka_master.rs:225](../../../src/http/handlers/admin/rezka_master.rs#L225) · [`assign_worker` · rezka_master.rs:295](../../../src/http/handlers/admin/rezka_master.rs#L295) · [`put_role_assignment` · role_store.rs:66](../../../src/store/role_store.rs#L66)

**Yaqin testlar** · [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201) · [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:90](../../../src/http/admin_route_tests/rezka_master.rs#L90) · [`test · master can move or add cutting apparatus and cannot save none` · rezka_master_role_test.dart:65](../../../../accord_mobile_v2/test/rezka_master_role_test.dart#L65)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-MACHINE-001](../operations/02-bosqich.md#cr-machine-001) | R1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-MACHINE-002](../operations/02-bosqich.md#cr-machine-002) | R1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-MACHINE-003](../operations/02-bosqich.md#cr-machine-003) | R1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-MACHINE-004](../operations/02-bosqich.md#cr-machine-004) | R1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-MACHINE-005](../operations/02-bosqich.md#cr-machine-005) | D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-006](../operations/02-bosqich.md#cr-machine-006) | G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-007](../operations/02-bosqich.md#cr-machine-007) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-008](../operations/02-bosqich.md#cr-machine-008) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-009](../operations/02-bosqich.md#cr-machine-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-010](../operations/02-bosqich.md#cr-machine-010) | D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-011](../operations/02-bosqich.md#cr-machine-011) | G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-012](../operations/02-bosqich.md#cr-machine-012) | R1 → R2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-013](../operations/02-bosqich.md#cr-machine-013) | D1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MACHINE-014](../operations/02-bosqich.md#cr-machine-014) | G1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-MACHINE-001

**rezka_master#1 → aparatchi#1** · P0 · COVERED

**Given** rezka_master#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 da oldindan Cut bor, tanlov bo‘sh emas, oldingi ID to‘plami mos.

**When** rezka_master#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Bosma va FILM o‘zgarmasligi tekshirilgan. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#machine).

Aniq dalil — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-MACHINE-002

**rezka_master#1 → aparatchi#1** · P0 · COVERED

**Given** rezka_master#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Olib tashlanadigan Cut’da aynan A1 Active.

**When** rezka_master#1 biriktirishni o‘zgartiradi.

**Then** 409, blocked_apparatus_ids. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#machine).

Aniq dalil — [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-MACHINE-003

**rezka_master#1 → aparatchi#1** · P0 · COVERED · [Q4](../open-questions/README.md#q4)

**Given** rezka_master#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Cut da A1 Paused, Frozen yoki RollDetached, o‘sha uskunada A2 Active.

**When** rezka_master#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** A2 ning ishi A1 ni olib tashlashga to‘sqinlik qilmaydi. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#machine).

Aniq dalil — [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-MACHINE-004

**rezka_master#1 → aparatchi#1** · P0 · COVERED

**Given** rezka_master#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Oldingi Cut to‘plami eskirgan yoki tanlov bo‘sh.

**When** rezka_master#1 biriktirishni o‘zgartiradi.

**Then** Konflikt yoki invalid selection. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#machine).

Aniq dalil — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-MACHINE-005

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** admin#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali mavjud ishsiz operatorga yangi doira beriladi.

**When** admin#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Haqiqiy roli va maqsadli tizim roli mos bo‘lishi kerak. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-006

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** brigader#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali mavjud ishsiz operatorga yangi doira beriladi.

**When** brigader#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — Haqiqiy roli va maqsadli tizim roli mos bo‘lishi kerak. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-007

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 apparat doirasini belgilaydi. brigader#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 boshqa xodimga doira berishga urinadi.

**When** A1 brigader#1 biriktirishini PUT qiladi.

**Then** Maxsus yo‘l masterga, umumiy yo‘l boshqaruvchiga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-008

**aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 apparat doirasini belgilaydi. admin#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 boshqa xodimga doira berishga urinadi.

**When** A1 admin#1 biriktirishini PUT qiladi.

**Then** Maxsus yo‘l masterga, umumiy yo‘l boshqaruvchiga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 apparat doirasini belgilaydi. rezka_master#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. A1 boshqa xodimga doira berishga urinadi.

**When** A1 rezka_master#1 biriktirishini PUT qiladi.

**Then** Maxsus yo‘l masterga, umumiy yo‘l boshqaruvchiga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-010

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [F4](../inconsistencies/README.md#f4) · [Q8](../open-questions/README.md#q8)

**Given** admin#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali faol Cut ID olib tashlanadi, boshqa ID qoladi.

**When** admin#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q8). Tekshiriladigan kod natijasi — Umumiy upsert’da R ga xos active-run tekshiruvi yo‘q. Session boshqa odamga avtomatik o‘tmaydi. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q8. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-011

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [F4](../inconsistencies/README.md#f4) · [Q8](../open-questions/README.md#q8)

**Given** brigader#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. Umumiy assignment orqali faol Cut ID olib tashlanadi, boshqa ID qoladi.

**When** brigader#1 biriktirishni o‘zgartiradi. aparatchi#1 yangi doirada kartani qayta ochadi.

**Then** Biznes qarori ochiq (Q8). Tekshiriladigan kod natijasi — Umumiy upsert’da R ga xos active-run tekshiruvi yo‘q. Session boshqa odamga avtomatik o‘tmaydi. Aparatchining saqlangan canonical ro‘yxati yangilanadi. R yo‘li faqat faol Cut qismini almashtiradi. Boshqa apparatlar va item guruhlar qoladi. Live invalidation. Ishchi detailni yangidan olishi kerak. Eski doiradagi Start rad etiladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `PUT /v1/mobile/admin/role-assignments` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q8. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-012

**rezka_master#1 → rezka_master#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. rezka_master#1 A1 doirasini yangilagan, rezka_master#2 eski previous_apparatus_ids bilan qoldi.

**When** rezka_master#2 A1 ning eskirgan talqinini yuboradi.

**Then** Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-013

**admin#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** admin#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. admin#1 A1 doirasini yangilagan, rezka_master#1 eski previous_apparatus_ids bilan qoldi.

**When** rezka_master#1 A1 ning eskirgan talqinini yuboradi.

**Then** Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MACHINE-014

**brigader#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** brigader#1 apparat doirasini belgilaydi. aparatchi#1 o‘z navbati, aktiv ish va assignment bilan bog‘langan. brigader#1 A1 doirasini yangilagan, rezka_master#1 eski previous_apparatus_ids bilan qoldi.

**When** rezka_master#1 A1 ning eskirgan talqinini yuboradi.

**Then** Master so‘rovida stale tanlov bloklanadi. Birinchi yozuv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/workers`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#machine).

Yaqin test — [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## DETAIL

### Worker queue va boshqa apparat kartasi

**Flutter va state** · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:339](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L339) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:351](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L351) · [`_workerSelectedApparatus` · production_orders_state.dart:1007](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L1007) · [`isAssignedWatchApparatus` · apparatus_tabs.dart:71](../../../../accord_mobile_v2/lib/src/features/production/logic/worker/apparatus_tabs.dart#L71) · [`_loadProductionMapQueueSnapshot` · mobile_api_admin_queue_state_models_part_02.dart:96](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L96) · [`role_routes` · role_routes.dart:3](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L3) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/sequence`

**Router** · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138)

**Ruxsat** · Login, real capability va doira qayta hisoblanadi. worker_scope, detail, order_id va apparatus aniq bo‘lishi kerak.

**ERP, domen va saqlash** · [`show_all_worker_apparatus` · app.rs:160](../../../src/app.rs#L160) · [`scope_token` · worker_snapshot.rs:69](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L69) · [`read_detail` · worker_snapshot.rs:269](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L269) · [`production_map_sequence` · part_02.rs:33](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L33) · [`effective_apparatus_sequence_excluding` · sequence.rs:12](../../../src/core/production_map/queue/sequence.rs#L12) · [`effective_apparatus_sequences` · apparatus_sequences.rs:8](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L8) · [`production_map_sequence` · part_02.rs:71](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L71) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`principal_assigned_apparatus` · roles.rs:193](../../../src/core/admin/service/roles.rs#L193) · [`principal_assignment` · roles.rs:273](../../../src/core/admin/service/roles.rs#L273) · [`commit_once` · sequence_move.rs:108](../../../src/db/postgres_production_map/sequence_move.rs#L108) · [`apparatus_queue_states` · maps.rs:313](../../../src/db/postgres_production_map_parts/maps.rs#L313)

**Yaqin testlar** · [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201) · [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:90](../../../src/http/admin_route_tests/rezka_master.rs#L90) · [`effective_sequence_appends_unsequenced_orders_oldest_first` · tests.rs:158](../../../src/core/production_map/queue_state/tests.rs#L158) · [`effective_sequence_excludes_frozen_orders_without_readding_them` · tests.rs:196](../../../src/core/production_map/queue_state/tests.rs#L196) · [`effective_sequence_only_contains_visible_unique_ids` · tests.rs:357](../../../src/core/production_map/queue_state/tests.rs#L357) · [`new` · worker_queue_window.rs:64](../../../tests/worker_queue_window.rs#L64)

**Yozma asos** · [`worker-queue-window` · worker-queue-window.md:3](../../../docs/worker-queue-window.md#L3)

**Obyektlar** · order yoki stage control, request_id, assignment, queue va shu sessiya tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-DETAIL-001](../operations/02-bosqich.md#cr-detail-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-DETAIL-002](../operations/02-bosqich.md#cr-detail-002) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-DETAIL-003](../operations/02-bosqich.md#cr-detail-003) | A1 → A1 | UNKNOWN | DENIED | ALLOWED | DENIED | CONFLICT |
| [CR-DETAIL-004](../operations/02-bosqich.md#cr-detail-004) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DETAIL-005](../operations/02-bosqich.md#cr-detail-005) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DETAIL-006](../operations/02-bosqich.md#cr-detail-006) | A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DETAIL-007](../operations/02-bosqich.md#cr-detail-007) | R1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DETAIL-008](../operations/02-bosqich.md#cr-detail-008) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DETAIL-009](../operations/02-bosqich.md#cr-detail-009) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DETAIL-010](../operations/02-bosqich.md#cr-detail-010) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-DETAIL-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Testdagi window-worker, CUT asset-010, zakaz-000, shu uskuna biriktirilgan.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** 200 va bitta karta. Keyingi assert alohida. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#detail).

Aniq dalil — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259). E02 va yakka takrorda bir xil funksiya. 301-qatorgacha oldingi assertlar o‘tgan. [Bajarildi · E02](../test-coverage/runs.md).

#### CR-DETAIL-002

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. O‘z ro‘yxatida faqat asset-010 bor. show_all=false, asset-007 so‘raldi.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** 403. Biriktirilgan uskunadagi boshqa order 404. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#detail).

Aniq dalil — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259). E02 va yakka takrorda bir xil funksiya. 301-qatorgacha oldingi assertlar o‘tgan. [Bajarildi · E02](../test-coverage/runs.md).

#### CR-DETAIL-003

**aparatchi#1 → aparatchi#1** · P0 · CONFLICT · [F3](../inconsistencies/README.md#f3) · [Q9](../open-questions/README.md#q9)

**Given** aparatchi#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. O‘z ro‘yxatida Cut asset-010 bor. worker_show_all_apparatus_tabs=true. asset-007, zakaz-unrelated so‘raldi.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q9). Tekshiriladigan kod natijasi — Test 200 kutadi. Kod Cut biriktirilsa show_all ni false qiladi. 403 ikki marta kuzatildi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q9. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#detail).

Aniq dalil — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:301](../../../tests/worker_queue_window/worker_list.rs#L301). E02 va yakka takrorda bir xil funksiya. 301-qatorgacha oldingi assertlar o‘tgan. [Bajarildi · E02](../test-coverage/runs.md).

#### CR-DETAIL-004

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. O‘qish davomida assignment almashtirildi.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Eski scope’dagi boshqaruv nashr qilinmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201).

#### CR-DETAIL-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ish navbatida. aparatchi#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. aparatchi#1 ro‘yxatida bor va order shu navbatda.

**When** aparatchi#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DETAIL-006

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ish navbatida. rezka_master#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. rezka_master#1 ro‘yxatida bor va order shu navbatda.

**When** rezka_master#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DETAIL-007

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ish navbatida. rezka_master#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. rezka_master#1 ro‘yxatida bor va order shu navbatda.

**When** rezka_master#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DETAIL-008

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** rezka_master#1 ish navbatida. rezka_master#2 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. rezka_master#2 ro‘yxatida bor va order shu navbatda.

**When** rezka_master#2 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DETAIL-009

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q39](../open-questions/README.md#q39)

**Given** aparatchi#1 ish navbatida. aparatchi#2 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. Faol Cut umumiy. aparatchi#2 ro‘yxatida bor va order shu navbatda.

**When** aparatchi#2 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** Biznes qarori ochiq (Q39). Tekshiriladigan kod natijasi — R uchun barcha active Cut, A uchun uning haqiqiy IDlari tekshiriladi. Scope va revision bilan bitta canonical karta, mos controls. O‘qish bandlik, navbat va jurnalga yozmaydi. Yangi scope bilan kirish. Detail javobi yozish vakolati bermaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q39. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_does_not_publish_authority_after_assignment_changes_during_read` · worker_detail.rs:201](../../../tests/worker_queue_window/worker_detail.rs#L201). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DETAIL-010

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ish navbatida. rezka_master#1 o‘z profilidan ayni yoki boshqa apparat kartasini so‘raydi. R bosma kartasini so‘raydi.

**When** rezka_master#1 GET sequence, worker_scope=true va detail=true yuboradi.

**Then** show_all yoqilgan bo‘lsa ham R faqat Cut. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#detail).

Yaqin test — [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:90](../../../src/http/admin_route_tests/rezka_master.rs#L90).
