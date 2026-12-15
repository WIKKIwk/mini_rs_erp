# Oquv

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [O‘quv rejimi, xarita va virtual kirim](../operations/17-oquv.md#train) | 9 | 0 | 4 | 5 | 0 | 0 | 0 |
| [O‘quv ishini davom ettirish va reset](../operations/17-oquv.md#trrun) | 12 | 0 | 6 | 6 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## TRAIN

### O‘quv rejimi, xarita va virtual kirim

**Flutter va state** · [`_load` · admin_training_screen__AdminTrainingScreenState_methods_01.dart:16](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L16) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminSetTrainingApparatusMode` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart:80](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L80) · [`adminSaveTrainingProductionMap` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart:276](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L276) · [`adminDeleteTrainingRawMaterial` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart:87](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L87) · [`adminGenerateTrainingInputBatches` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart:141](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L141) · [`adminDeleteTrainingInputBatch` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart:242](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L242) · [`uploadTrainingCalculateOrderImage` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart:128](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L128) · [`uploadReturnedPaintImage` · mobile_api_boyoqchi.dart:91](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L91) · [`adminTrainingApparatusModes` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart:26](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L26) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348) · [`adminTrainingProductionMaps` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart:344](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L344) · [`adminTrainingInputBatches` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L32) · [`uploadTrainingReturnedPaintImage` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart:152](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L152)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/training/apparatus` · `PUT /v1/mobile/admin/training/apparatus` · `GET /v1/mobile/admin/production-maps/sequence` · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/training/production-maps` · `PUT /v1/mobile/admin/training/production-maps` · `PUT /v1/mobile/admin/training/production-maps/with-order` · `DELETE /v1/mobile/admin/training/production-maps` · `GET /v1/mobile/admin/training/input-batches` · `POST /v1/mobile/admin/training/input-batches` · `DELETE /v1/mobile/admin/training/input-batches` · `POST /v1/mobile/admin/training/images` · `DELETE /v1/mobile/admin/training/images` · `GET /v1/mobile/admin/training/images/view`

**Router** · [`production_routes` · production.rs:78](../../../src/http/router/mobile/admin_route_parts/production.rs#L78) · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:94](../../../src/http/router/mobile/admin_route_parts/production.rs#L94) · [`production_routes` · production.rs:98](../../../src/http/router/mobile/admin_route_parts/production.rs#L98) · [`production_routes` · production.rs:102](../../../src/http/router/mobile/admin_route_parts/production.rs#L102) · [`production_routes` · production.rs:110](../../../src/http/router/mobile/admin_route_parts/production.rs#L110) · [`production_routes` · production.rs:114](../../../src/http/router/mobile/admin_route_parts/production.rs#L114)

**Ruxsat** · Training boshqaruvi admin.access yoki production.map.manage, G routeri /admin/training ni ochmaydi. Faqat A worker_training_overlay oladi.

**ERP, domen va saqlash** · [`worker_training_overlay` · part_02.rs:246](../../../src/http/handlers/admin/training_parts/part_02.rs#L246) · [`training_input_batches` · part_06.rs:401](../../../src/http/handlers/admin/training_parts/part_06.rs#L401) · [`allows` · brigader.rs:108](../../../src/http/router/mobile/brigader.rs#L108) · [`set_apparatus_mode` · part_02.rs:222](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L222) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`training_apparatus_modes` · part_07.rs:57](../../../src/http/handlers/admin/training_parts/part_07.rs#L57) · [`worker_training_overlay` · part_02.rs:242](../../../src/http/handlers/admin/training_parts/part_02.rs#L242) · [`merge_worker_training_overlay` · part_03.rs:103](../../../src/http/handlers/admin/training_parts/part_03.rs#L103) · [`production_map_queue_action` · queue_actions.rs:95](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L95) · [`training_production_maps` · part_06.rs:248](../../../src/http/handlers/admin/training_parts/part_06.rs#L248) · [`training_production_map_save_with_order` · part_07.rs:2](../../../src/http/handlers/admin/training_parts/part_07.rs#L2) · [`snapshot_new_training_order_rezka_kadr_count` · part_01.rs:14](../../../src/http/handlers/admin/training_parts/part_01.rs#L14) · [`training_input_batches` · part_06.rs:304](../../../src/http/handlers/admin/training_parts/part_06.rs#L304) · [`training_input_batches` · part_06.rs:360](../../../src/http/handlers/admin/training_parts/part_06.rs#L360) · [`training_input_batches` · part_06.rs:428](../../../src/http/handlers/admin/training_parts/part_06.rs#L428) · [`training_input_stage_for_map` · part_01.rs:198](../../../src/http/handlers/admin/training_parts/part_01.rs#L198) · [`training_order_image_upload` · part_07.rs:338](../../../src/http/handlers/admin/training_parts/part_07.rs#L338) · [`training_order_image_view` · part_07.rs:426](../../../src/http/handlers/admin/training_parts/part_07.rs#L426) · [`image_extension` · part_08.rs:30](../../../src/http/handlers/admin/training_parts/part_08.rs#L30) · [`prepare_map_for_save` · part_01.rs:93](../../../src/db/postgres_training_workspace_parts/part_01.rs#L93) · [`save_map_with_order` · part_01.rs:90](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L90) · [`delete_order` · postgres_training_workspace_delete.rs:4](../../../src/db/postgres_training_workspace_delete.rs#L4) · [`generate_training_input_batches` · part_01.rs:264](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L264) · [`delete_training_input_batch` · part_02.rs:3](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L3) · [`put_training_progress_batches` · part_02.rs:121](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L121) · [`save_image` · part_03.rs:233](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L233) · [`image` · part_03.rs:261](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L261) · [`delete_image` · part_03.rs:286](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L286)

**Yaqin testlar** · [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414) · [`test · training toggle writes the dedicated canonical-id mode switch` · admin_training_mode_bridge_test.dart:54](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L54) · [`test · training page reads its mode from the dedicated switch` · admin_training_mode_bridge_test.dart:83](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L83) · [`new_training_order_snapshots_rezka_frame_count` · training_inline_tests.rs:158](../../../src/http/handlers/admin/training_inline_tests.rs#L158) · [`deleting_training_order_removes_only_its_queue_states` · training_workspace.rs:22](../../../src/db/tests/training_workspace.rs#L22) · [`training_map_save_requires_existing_primary_and_alternative_apparatus_ids` · training_workspace.rs:136](../../../src/db/tests/training_workspace.rs#L136) · [`test · training order flow includes the selected apparatus stage` · admin_training_order_flow_test.dart:35](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart#L35) · [`test · order flow rejects a display name without canonical apparatus id` · admin_training_order_flow_test.dart:72](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart#L72) · [`cold_glue_training_reuses_lamination_input_and_preserves_its_identity` · training_inline_tests.rs:195](../../../src/http/handlers/admin/training_inline_tests.rs#L195) · [`laminatsiya_training_map_gets_virtual_bosma_input` · training_inline_tests.rs:218](../../../src/http/handlers/admin/training_inline_tests.rs#L218) · [`rezka_training_map_gets_virtual_laminatsiya_input` · training_inline_tests.rs:262](../../../src/http/handlers/admin/training_inline_tests.rs#L262) · [`unsupported_training_map_does_not_get_virtual_input` · training_inline_tests.rs:431](../../../src/http/handlers/admin/training_inline_tests.rs#L431) · [`test · missing training generation endpoint does not use legacy map fallback` · admin_training_api_test_cases_resplit_part_01.dart:26](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L26) · [`test · training rezka order gets a Laminatsiya input batch on generation` · admin_training_api_test_cases_resplit_part_02.dart:5](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart#L5)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TRAIN-001](../operations/17-oquv.md#cr-train-001) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRAIN-002](../operations/17-oquv.md#cr-train-002) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRAIN-003](../operations/17-oquv.md#cr-train-003) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRAIN-004](../operations/17-oquv.md#cr-train-004) | D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRAIN-005](../operations/17-oquv.md#cr-train-005) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRAIN-006](../operations/17-oquv.md#cr-train-006) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRAIN-007](../operations/17-oquv.md#cr-train-007) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRAIN-008](../operations/17-oquv.md#cr-train-008) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRAIN-009](../operations/17-oquv.md#cr-train-009) | D1 → D2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TRAIN-001

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q54](../open-questions/README.md#q54)

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Mode yoqilgan va A ga assignment mavjud.

**When** aparatchi#1 mos o‘quv buyurtmasini ko‘radi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Virtual Laminatsiya uchun Bosma, Cut uchun oldingi Laminatsiya kirimi mumkin. training- prefiksi, amaldagi mode va canonical assignment kesishmasida virtual xarita bor. Jonli WIP, stock yoki ishlab chiqarish orderiga yozilmaydi. Virtual kirimni xodim o‘quv Start orqali ishlatishi mumkin. Manbani tahrirlashni ish boshlanganidan keyin takrorlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/training/apparatus` · `GET /v1/mobile/admin/production-maps/sequence` · `GET /v1/mobile/admin/training/production-maps`

**Talab asosi** · Ochiq qaror Q54. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#train).

Yaqin test — [`laminatsiya_training_map_gets_virtual_bosma_input` · training_inline_tests.rs:218](../../../src/http/handlers/admin/training_inline_tests.rs#L218) · [`rezka_training_map_gets_virtual_laminatsiya_input` · training_inline_tests.rs:262](../../../src/http/handlers/admin/training_inline_tests.rs#L262).

#### CR-TRAIN-002

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Ayni faol Cut bo‘lsa ham R training orderni ijro qilmoqchi.

**When** rezka_master#1 training- prefiksli orderda Start qiladi.

**Then** queue_actions maxsus rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRAIN-003

**admin#1 → brigader#1** · P1 · NOT_COVERED

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Oddiy training workspace yozuvi.

**When** brigader#1 o‘quv xaritasini saqlaydi.

**Then** G va I kabi tor routerlar yoki buyruq vakolati to‘sadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/training/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRAIN-004

**admin#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Oddiy training workspace yozuvi.

**When** tayyorlov_masteri#1 o‘quv xaritasini saqlaydi.

**Then** G va I kabi tor routerlar yoki buyruq vakolati to‘sadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/training/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRAIN-005

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Oddiy training workspace yozuvi.

**When** aparatchi#1 o‘quv xaritasini saqlaydi.

**Then** G va I kabi tor routerlar yoki buyruq vakolati to‘sadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/training/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRAIN-006

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Yangi xarita, ruxsat va canonical apparat IDs.

**When** admin#1 order yaratadi va 1–100 dona virtual input so‘raydi.

**Then** Virtual manba haqiqiy apparatus IDga teng bo‘lib qolmaydi. Alohida training jadvallari. Virtual label real material sarfi emas. Virtual kirimni xodim o‘quv Start orqali ishlatishi mumkin. Manbani tahrirlashni ish boshlanganidan keyin takrorlab bo‘lmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/training/production-maps/with-order` · `POST /v1/mobile/admin/training/input-batches`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414).

#### CR-TRAIN-007

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q54](../open-questions/README.md#q54)

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Yangi xarita, ruxsat va canonical apparat IDs.

**When** admin#2 order yaratadi va 1–100 dona virtual input so‘raydi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Virtual manba haqiqiy apparatus IDga teng bo‘lib qolmaydi. Alohida training jadvallari. Virtual label real material sarfi emas. Virtual kirimni xodim o‘quv Start orqali ishlatishi mumkin. Manbani tahrirlashni ish boshlanganidan keyin takrorlab bo‘lmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/training/production-maps/with-order` · `POST /v1/mobile/admin/training/input-batches`

**Talab asosi** · Ochiq qaror Q54. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414).

#### CR-TRAIN-008

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. Virtual navbat yoki batch allaqachon boshlangan.

**When** admin#1 yaroqli eski to‘plam o‘rniga yangi batch yaratadi.

**Then** Faol input setni yangidan yaratish blok. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/training/apparatus` · `GET /v1/mobile/admin/production-maps/sequence` · `GET /v1/mobile/admin/training/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301).

#### CR-TRAIN-009

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q54](../open-questions/README.md#q54)

**Given** admin#1 ishlab chiqarishdan ajratilgan mashq tayyorlagan. D1 ning o‘quv rasmi id si bor.

**When** admin#2 D1 rasmiga bevosita kiradi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Lookup yoki delete owner_key(admin,current_ref) bilan. Rasm boshqa ownerga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/training/images/view`

**Talab asosi** · Ochiq qaror Q54. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#train).

Yaqin test — [`training_selection_is_independent_of_display_rename` · training_inline_tests.rs:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) · [`training_virtual_input_cannot_be_a_production_apparatus_id` · training_inline_tests.rs:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TRRUN

### O‘quv ishini davom ettirish va reset

**Flutter va state** · [`_load` · admin_training_screen__AdminTrainingScreenState_methods_01.dart:16](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L16) · [`loadCompletedProductionOrders` · production_orders_repository.dart:21](../../../../accord_mobile_v2/lib/src/features/production/data/production_orders_repository.dart#L21) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminDeleteTrainingRawMaterial` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart:49](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L49) · [`adminTrainingInputBatches` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L32) · [`adminRestartTraining` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart:202](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L202) · [`adminRestartTraining` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart:285](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L285) · [`adminRestartTraining` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart:177](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L177) · [`adminLinkTrainingRawMaterial` · mobile_api_admin_training_declarations_part_02.dart:45](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_declarations_part_02.dart#L45) · [`adminTrainingRawMaterialAssignments` · mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart:364](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L364) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/training/raw-material-assignments` · `POST /v1/mobile/admin/training/raw-material-assignments` · `DELETE /v1/mobile/admin/training/raw-material-assignments` · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/training/completed-orders` · `GET /v1/mobile/admin/training/statuses` · `POST /v1/mobile/admin/training/restart` · `GET /v1/mobile/admin/production-maps/sequence`

**Router** · [`production_routes` · production.rs:106](../../../src/http/router/mobile/admin_route_parts/production.rs#L106) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:86](../../../src/http/router/mobile/admin_route_parts/production.rs#L86) · [`production_routes` · production.rs:90](../../../src/http/router/mobile/admin_route_parts/production.rs#L90) · [`production_routes` · production.rs:82](../../../src/http/router/mobile/admin_route_parts/production.rs#L82) · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138)

**Ruxsat** · A ning faol o‘quv overlayi, queue.manage va state bo‘yicha training control. Reset admin yoki map.manage, training workspace endpointi.

**ERP, domen va saqlash** · [`training_queue_action` · part_04.rs:20](../../../src/http/handlers/admin/training_parts/part_04.rs#L20) · [`training_queue_action` · part_04.rs:270](../../../src/http/handlers/admin/training_parts/part_04.rs#L270) · [`training_queue_action` · part_04.rs:337](../../../src/http/handlers/admin/training_parts/part_04.rs#L337) · [`allowed_actions_for_control` · policy.rs:68](../../../src/core/production_map/queue/policy.rs#L68) · [`reset_queue_states` · part_03.rs:89](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L89) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`training_raw_material_assignments` · part_07.rs:263](../../../src/http/handlers/admin/training_parts/part_07.rs#L263) · [`training_queue_action` · part_04.rs:19](../../../src/http/handlers/admin/training_parts/part_04.rs#L19) · [`training_queue_action` · part_04.rs:228](../../../src/http/handlers/admin/training_parts/part_04.rs#L228) · [`training_queue_action` · part_04.rs:265](../../../src/http/handlers/admin/training_parts/part_04.rs#L265) · [`training_queue_action_controls` · part_06.rs:78](../../../src/http/handlers/admin/training_parts/part_06.rs#L78) · [`training_queue_action` · part_04.rs:125](../../../src/http/handlers/admin/training_parts/part_04.rs#L125) · [`training_queue_action` · part_04.rs:168](../../../src/http/handlers/admin/training_parts/part_04.rs#L168) · [`training_queue_action` · part_04.rs:208](../../../src/http/handlers/admin/training_parts/part_04.rs#L208) · [`training_queue_action` · part_04.rs:318](../../../src/http/handlers/admin/training_parts/part_04.rs#L318) · [`training_rezka_progress_metrics_are_complete` · part_04.rs:449](../../../src/http/handlers/admin/training_parts/part_04.rs#L449) · [`training_laminatsiya_partial_metrics_are_complete` · part_05.rs:2](../../../src/http/handlers/admin/training_parts/part_05.rs#L2) · [`training_complete_requires_full_report` · part_06.rs:213](../../../src/http/handlers/admin/training_parts/part_06.rs#L213) · [`training_completed_orders` · part_07.rs:123](../../../src/http/handlers/admin/training_parts/part_07.rs#L123) · [`training_order_statuses` · part_07.rs:168](../../../src/http/handlers/admin/training_parts/part_07.rs#L168) · [`training_restart` · part_07.rs:94](../../../src/http/handlers/admin/training_parts/part_07.rs#L94) · [`save_raw_material_assignment` · part_01.rs:165](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L165) · [`delete_raw_material_assignment` · part_01.rs:221](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L221) · [`put_queue_state_with_event` · part_02.rs:338](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L338) · [`completed_queue_events_for_actor` · part_03.rs:40](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L40) · [`queue_state_records` · part_02.rs:274](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L274) · [`training_raw_material_start_requirements` · part_03.rs:22](../../../src/http/handlers/admin/training_parts/part_03.rs#L22) · [`training_raw_material_start_requirements` · part_03.rs:50](../../../src/http/handlers/admin/training_parts/part_03.rs#L50)

**Yaqin testlar** · [`test · training raw material is linked to order and apparatus state` · admin_training_api_test_cases_resplit_part_01.dart:61](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L61) · [`training_input_qr_order_id_is_case_insensitive` · training_inline_tests.rs:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374) · [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301) · [`rezka_training_output_matches_production_frame_fan_out` · training_inline_tests.rs:480](../../../src/http/handlers/admin/training_inline_tests.rs#L480) · [`intermediate_training_rezka_uses_configured_output_groups` · training_inline_tests.rs:578](../../../src/http/handlers/admin/training_inline_tests.rs#L578) · [`rezka_training_output_requires_kadr_count_before_state_change` · training_inline_tests.rs:638](../../../src/http/handlers/admin/training_inline_tests.rs#L638) · [`test · training input batch set keeps partial and final completion separate` · admin_training_api_test_cases_resplit_part_02.dart:237](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart#L237)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [O‘quv rejimi, xarita va virtual kirim](../operations/17-oquv.md#train)

**Obyektlar** · training identity, virtual order va real ishlab chiqarishdan ajratilgan yozuvlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TRRUN-001](../operations/17-oquv.md#cr-trrun-001) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRRUN-002](../operations/17-oquv.md#cr-trrun-002) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRRUN-003](../operations/17-oquv.md#cr-trrun-003) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRRUN-004](../operations/17-oquv.md#cr-trrun-004) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRRUN-005](../operations/17-oquv.md#cr-trrun-005) | A1 → A2 → A3 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRRUN-006](../operations/17-oquv.md#cr-trrun-006) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRRUN-007](../operations/17-oquv.md#cr-trrun-007) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRRUN-008](../operations/17-oquv.md#cr-trrun-008) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRRUN-009](../operations/17-oquv.md#cr-trrun-009) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRRUN-010](../operations/17-oquv.md#cr-trrun-010) | D1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRRUN-011](../operations/17-oquv.md#cr-trrun-011) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRRUN-012](../operations/17-oquv.md#cr-trrun-012) | A1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-TRRUN-001

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Virtual Cut uchun kadrlar va o‘lchovlar to‘liq.

**When** aparatchi#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Kunlik tarixda haqiqiy mahsulot bilan aralashmaslik. Joriy training control bo‘yicha tanlash. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301) · [`rezka_training_output_matches_production_frame_fan_out` · training_inline_tests.rs:480](../../../src/http/handlers/admin/training_inline_tests.rs#L480).

#### CR-TRRUN-002

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Kadr soni yetishmaydi.

**When** aparatchi#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Output oldidan rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`rezka_training_output_requires_kadr_count_before_state_change` · training_inline_tests.rs:638](../../../src/http/handlers/admin/training_inline_tests.rs#L638).

#### CR-TRRUN-003

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q37](../open-questions/README.md#q37)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Bir xil training apparatus mode va ikkala profilga assignment berilgan.

**When** aparatchi#2 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Biznes qarori ochiq (Q37). Tekshiriladigan kod natijasi — Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q37. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRRUN-004

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P1 · NOT_COVERED · [Q37](../open-questions/README.md#q37)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Bir xil training apparatus mode va ikkala profilga assignment berilgan.

**When** aparatchi#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Biznes qarori ochiq (Q37). Tekshiriladigan kod natijasi — Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q37. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRRUN-005

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P1 · NOT_COVERED · [Q37](../open-questions/README.md#q37)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Bir xil training apparatus mode va ikkala profilga assignment berilgan.

**When** aparatchi#3 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** Biznes qarori ochiq (Q37). Tekshiriladigan kod natijasi — Training control saqlangan state bilan ishlaydi, jonli session.worker_ref ga xos Re-pause protokoli bu yo‘lda yo‘q. mini_training_queue_states, queue_events va batchlar birga. Qolgan input bo‘lsa birinchi Complete butun orderni yopmaydi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** A3 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q37. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRRUN-006

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Operator sifatida training queue-action so‘ralgan.

**When** rezka_master#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** A overlay yo‘q yoki R maxsus to‘sig‘i bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`test · training raw material is linked to order and apparatus state` · admin_training_api_test_cases_resplit_part_01.dart:61](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L61) · [`training_input_qr_order_id_is_case_insensitive` · training_inline_tests.rs:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRRUN-007

**aparatchi#1 → admin#1** · P1 · NOT_COVERED

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Operator sifatida training queue-action so‘ralgan.

**When** admin#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** A overlay yo‘q yoki R maxsus to‘sig‘i bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`test · training raw material is linked to order and apparatus state` · admin_training_api_test_cases_resplit_part_01.dart:61](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L61) · [`training_input_qr_order_id_is_case_insensitive` · training_inline_tests.rs:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRRUN-008

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED

**Given** aparatchi#1 virtual xaritada ishni boshlagan. Operator sifatida training queue-action so‘ralgan.

**When** brigader#1 qolgan o‘quv WIP bilan ruxsatli amalni bajaradi.

**Then** A overlay yo‘q yoki R maxsus to‘sig‘i bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`test · training raw material is linked to order and apparatus state` · admin_training_api_test_cases_resplit_part_01.dart:61](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L61) · [`training_input_qr_order_id_is_case_insensitive` · training_inline_tests.rs:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRRUN-009

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** D1 virtual apparat va o‘quv orderini tayyorlagan. Virtual xomashyo biriktirilgan. A1 hech bir barcode skan qilmagan.

**When** aparatchi#1 virtual Start yuboradi.

**Then** scan_satisfied=false. Virtual Start rad. O‘quv navbati avvalgi holatida. Real material, stock va operator tarixi o‘zgarmaydi. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_qr_order_id_is_case_insensitive` · training_inline_tests.rs:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374).

#### CR-TRRUN-010

**admin#1 → aparatchi#2** · P1 · PARTIALLY_COVERED

**Given** D1 virtual apparat va o‘quv orderini tayyorlagan. Virtual xomashyo biriktirilgan. A2 biriktirilgan to‘plamdan tashqari boshqa rulon QRini ham yuboradi.

**When** aparatchi#2 virtual Start yuboradi.

**Then** scan_satisfied=false. Virtual Start rad. O‘quv navbati avvalgi holatida. Real material, stock va operator tarixi o‘zgarmaydi. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_qr_order_id_is_case_insensitive` · training_inline_tests.rs:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374).

#### CR-TRRUN-011

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q54](../open-questions/README.md#q54)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. D1 apparat yoki umumiy o‘quv navbatini tozaladi.

**When** admin#1 restart qiladi, aparatchi#1 qayta o‘qiydi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Faqat mini_training queue va eventlar. Yangi ko‘rinishdan oldin eski controls bilan ishlash xavfli. Tanlangan trening scope qayta boshlanadi. Haqiqiy navbat va stock o‘z holida qoladi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/training/restart` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q54. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301).

#### CR-TRRUN-012

**aparatchi#1 → admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q54](../open-questions/README.md#q54)

**Given** aparatchi#1 virtual xaritada ishni boshlagan. D1 apparat yoki umumiy o‘quv navbatini tozaladi.

**When** admin#1 restart qiladi, aparatchi#1 qayta o‘qiydi.

**Then** Biznes qarori ochiq (Q54). Tekshiriladigan kod natijasi — Faqat mini_training queue va eventlar. Yangi ko‘rinishdan oldin eski controls bilan ishlash xavfli. Tanlangan trening scope qayta boshlanadi. Haqiqiy navbat va stock o‘z holida qoladi. Training tarixi actor_ref bo‘yicha. Haqiqiy production metraj, chiqindi va live WIPga qo‘shilmasin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/training/restart` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q54. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#trrun).

Yaqin test — [`training_input_batch_set_uses_partial_then_full_completion` · training_inline_tests.rs:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301).
