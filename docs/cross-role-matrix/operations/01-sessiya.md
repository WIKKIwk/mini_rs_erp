# Sessiya

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Start va bandlik](../operations/01-sessiya.md#start) | 26 | 1 | 1 | 24 | 0 | 0 | 1 |
| [O‘lchovli Pause va legacy DetachRoll](../operations/01-sessiya.md#pause) | 8 | 1 | 3 | 4 | 0 | 0 | 1 |
| [Smena topshirish va jismoniy rulonni yechish](../operations/01-sessiya.md#shift) | 9 | 0 | 2 | 7 | 0 | 0 | 0 |
| [Oddiy Resume](../operations/01-sessiya.md#resume) | 19 | 2 | 2 | 15 | 0 | 0 | 0 |
| [Re-pause vakolati va tarix](../operations/01-sessiya.md#repause) | 63 | 6 | 6 | 51 | 0 | 0 | 0 |
| [Temporary Pause](../operations/01-sessiya.md#temp) | 26 | 4 | 7 | 15 | 0 | 0 | 4 |
| [Vaqtinchalik pauzadan qaytish](../operations/01-sessiya.md#tempresume) | 36 | 1 | 6 | 29 | 0 | 0 | 1 |
| [Tegilmagan Startni bekor qilish](../operations/01-sessiya.md#cancel) | 11 | 5 | 0 | 6 | 0 | 0 | 0 |
| [Kirim skani va skan tarixini ko‘rish](../operations/01-sessiya.md#scanhistory) | 12 | 1 | 2 | 9 | 0 | 0 | 0 |
| [Skan qilingan bitta WIPni qaytarish va rollback](../operations/01-sessiya.md#return) | 15 | 5 | 0 | 10 | 0 | 0 | 0 |
| [Finishdan keyin Preview va Reopen](../operations/01-sessiya.md#reopen) | 13 | 6 | 4 | 3 | 0 | 0 | 0 |
| [Ish boshlanmasdan Reclose](../operations/01-sessiya.md#reclose) | 22 | 7 | 0 | 15 | 0 | 0 | 0 |
| [Bosma rang sinovi va qayta ochish](../operations/01-sessiya.md#preflight) | 17 | 2 | 0 | 15 | 0 | 0 | 2 |
| [Complete va yakuniy hisobot](../operations/01-sessiya.md#finish) | 25 | 3 | 0 | 22 | 0 | 0 | 3 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## START

### Start va bandlik

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`allows` · mobile_api_admin_queue_models_declarations_part_01.dart:274](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart#L274)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_started_progress` · build_started_progress.rs:73](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L73) · [`allowed_actions_for_control` · policy.rs:44](../../../src/core/production_map/queue/policy.rs#L44) · [`production_map_queue_action` · queue_actions.rs:95](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L95) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`production_map_queue_action` · queue_actions.rs:69](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L69) · [`production_map_queue_action` · queue_actions.rs:103](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L103) · [`production_map_queue_action` · queue_actions.rs:171](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L171) · [`next_queue_state` · state.rs:118](../../../src/core/production_map/queue/state.rs#L118) · [`build_started_progress` · build_started_progress.rs:32](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L32) · [`build_started_progress` · build_started_progress.rs:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) · [`first_actionable_order_id` · sequence.rs:50](../../../src/core/production_map/queue/sequence.rs#L50) · [`apply_queue_action` · actions.rs:7](../../../src/core/production_map/queue/actions.rs#L7) · [`apply_unordered_queue_action` · actions.rs:30](../../../src/core/production_map/queue/actions.rs#L30) · [`is_active` · state.rs:47](../../../src/core/production_map/queue/state.rs#L47) · [`put_order_run_session_tx` · helpers.rs:82](../../../src/db/postgres_production_map/progress/helpers.rs#L82) · [`put_queue_action_state_tx` · helpers.rs:366](../../../src/db/postgres_production_map/queue/helpers.rs#L366) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:259](../../../migrations/postgres/0001_mini_erp_foundation.sql#L259) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487) · [`bosma_strict_sequence_rejects_stale_start_and_resume` · service_flow.rs:2987](../../../src/core/production_map/tests/service_flow.rs#L2987) · [`start_and_complete_flow` · tests.rs:208](../../../src/core/production_map/queue_state/tests.rs#L208) · [`current_first_order_can_start_after_its_color_preflight_passes` · temporary_pause.rs:432](../../../tests/temporary_pause.rs#L432) · [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`strict_queue_start_and_resume_follow_the_current_sequence` · tests.rs:104](../../../src/core/production_map/queue_state/tests.rs#L104) · [`free_pick_resume_cannot_create_two_active_orders` · tests.rs:144](../../../src/core/production_map/queue_state/tests.rs#L144) · [`unordered_action_blocks_second_start_while_order_in_progress` · tests.rs:289](../../../src/core/production_map/queue_state/tests.rs#L289)

**Yozma asos** · [`temporary-order-pause` · temporary-order-pause.md:18](../../../docs/temporary-order-pause.md#L18)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-START-001](../operations/01-sessiya.md#cr-start-001) | D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-002](../operations/01-sessiya.md#cr-start-002) | D1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-003](../operations/01-sessiya.md#cr-start-003) | G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-004](../operations/01-sessiya.md#cr-start-004) | G1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-005](../operations/01-sessiya.md#cr-start-005) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-006](../operations/01-sessiya.md#cr-start-006) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-007](../operations/01-sessiya.md#cr-start-007) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-008](../operations/01-sessiya.md#cr-start-008) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-009](../operations/01-sessiya.md#cr-start-009) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-010](../operations/01-sessiya.md#cr-start-010) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-011](../operations/01-sessiya.md#cr-start-011) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-012](../operations/01-sessiya.md#cr-start-012) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-013](../operations/01-sessiya.md#cr-start-013) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-014](../operations/01-sessiya.md#cr-start-014) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-015](../operations/01-sessiya.md#cr-start-015) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-START-016](../operations/01-sessiya.md#cr-start-016) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-START-017](../operations/01-sessiya.md#cr-start-017) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-018](../operations/01-sessiya.md#cr-start-018) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-019](../operations/01-sessiya.md#cr-start-019) | R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-020](../operations/01-sessiya.md#cr-start-020) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-021](../operations/01-sessiya.md#cr-start-021) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-022](../operations/01-sessiya.md#cr-start-022) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-023](../operations/01-sessiya.md#cr-start-023) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-024](../operations/01-sessiya.md#cr-start-024) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-025](../operations/01-sessiya.md#cr-start-025) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-START-026](../operations/01-sessiya.md#cr-start-026) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-START-001

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** aparatchi#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi aparatchi#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-002

**admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** rezka_master#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi rezka_master#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-003

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** aparatchi#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi aparatchi#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-004

**brigader#1 → rezka_master#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** rezka_master#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi rezka_master#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-005

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** aparatchi#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** faol session A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-006

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** aparatchi#2 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** faol session A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-007

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** rezka_master#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** faol session A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-008

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** aparatchi#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** faol session R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-009

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** rezka_master#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** faol session R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-010

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** rezka_master#2 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** faol session R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-011

**admin#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** aparatchi#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-012

**admin#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** rezka_master#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-013

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** aparatchi#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-014

**brigader#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** rezka_master#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-015

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Biriktirilgan A1 oldingi ishni vaqtincha pauza qilgan. Free pick rejimida navbat boshida bo‘lmagan shoshilinch ish bor.

**When** aparatchi#1 Start yuboradi.

**Then** Erkin tanlash tartibni cheklamaydi. Navbat in_progress, yangi sessiya egasi aparatchi#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#start).

Aniq dalil — [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). [Bajarildi · E00](../test-coverage/runs.md).

#### CR-START-016

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Strict sequence. Oldingi tugallanmagan ish pauzada va birinchi. Boshqa ish tanlangan.

**When** aparatchi#1 Start yuboradi.

**Then** Ustuvorlik oldingi ishda. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307).

#### CR-START-017

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** brigader#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-018

**aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** admin#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-019

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** brigader#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya R1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-020

**rezka_master#1 → admin#1** · P0 · NOT_COVERED

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** admin#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya R1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-021

**admin#1 → brigader#1** · P0 · NOT_COVERED · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** brigader#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi brigader#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q2. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-022

**admin#1 → admin#1** · P0 · NOT_COVERED · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** admin#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi admin#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q2. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-023

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** admin#2 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi admin#2. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** D2 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya D2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q2. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-024

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** brigader#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi brigader#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q2. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-025

**brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** brigader#2 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi brigader#2. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** G2 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya G2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q2. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-START-026

**brigader#1 → admin#1** · P0 · NOT_COVERED · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** admin#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi admin#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q2. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#start).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PAUSE

### O‘lchovli Pause va legacy DetachRoll

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`canonical_queue_action` · queue_action_rules.rs:1](../../../src/http/handlers/admin/production_maps/queue_action_rules.rs#L1) · [`next_queue_state` · state.rs:137](../../../src/core/production_map/queue/state.rs#L137) · [`build_output_progress` · build_output_progress.rs:188](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L188) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`creates_resumable_output` · state.rs:106](../../../src/core/production_map/queue/state.rs#L106) · [`allowed_actions_for_control` · policy.rs:65](../../../src/core/production_map/queue/policy.rs#L65) · [`build_output_progress` · build_output_progress.rs:309](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L309) · [`queue_action_intent` · queue_action_intent.rs:39](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L39) · [`allowed_actions_for_control` · policy.rs:61](../../../src/core/production_map/queue/policy.rs#L61) · [`queue_action_intent` · queue_action_intent.rs:54](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L54) · [`build_output_progress` · build_output_progress.rs:477](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L477) · [`build_resumed_progress` · build_resumed_progress.rs:255](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L255) · [`attach_checkpoint` · re_pause.rs:60](../../../src/core/production_map/re_pause.rs#L60) · [`put_order_run_session_tx` · helpers.rs:82](../../../src/db/postgres_production_map/progress/helpers.rs#L82) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`laminatsiya_pause_does_not_persist_leftover_or_order_waste_metrics` · laminatsiya.rs:990](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L990) · [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`roll_detached_order_can_freeze_unfreeze_and_refreeze` · order_control.rs:1356](../../../src/core/production_map/tests/order_control.rs#L1356) · [`progress_actions_pause_resume_and_complete_active_order` · tests.rs:224](../../../src/core/production_map/queue_state/tests.rs#L224)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PAUSE-001](../operations/01-sessiya.md#cr-pause-001) | A1 → A1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAUSE-002](../operations/01-sessiya.md#cr-pause-002) | R1 → R1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAUSE-003](../operations/01-sessiya.md#cr-pause-003) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAUSE-004](../operations/01-sessiya.md#cr-pause-004) | A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAUSE-005](../operations/01-sessiya.md#cr-pause-005) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAUSE-006](../operations/01-sessiya.md#cr-pause-006) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAUSE-007](../operations/01-sessiya.md#cr-pause-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAUSE-008](../operations/01-sessiya.md#cr-pause-008) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |

#### CR-PAUSE-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. R uchun Cut, sog‘lom kadrlar va majburiy diametr berilgan.

**When** aparatchi#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Berilgan shartlarda ruxsat. Core’dagi bevosita Pause va HTTP normalizatsiyasi alohida. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa aparatchi#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** hisobot A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not` · queue_action_tests.rs:46](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L46).

#### CR-PAUSE-002

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. R uchun Cut, sog‘lom kadrlar va majburiy diametr berilgan.

**When** rezka_master#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Berilgan shartlarda ruxsat. Core’dagi bevosita Pause va HTTP normalizatsiyasi alohida. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa rezka_master#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** hisobot R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not` · queue_action_tests.rs:46](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L46).

#### CR-PAUSE-003

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** aparatchi#2 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa aparatchi#2 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** hisobot A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAUSE-004

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** rezka_master#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa rezka_master#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** hisobot R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAUSE-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** aparatchi#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa aparatchi#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** hisobot A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAUSE-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** rezka_master#2 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa rezka_master#2 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** hisobot R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`worker_roll_detach_has_canonical_status_without_pausing_order` · service_flow.rs:2771](../../../src/core/production_map/tests/service_flow.rs#L2771) · [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAUSE-007

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Oddiy Pause uchun o‘lchov yo‘q. Temporary marker yuborilmagan.

**When** aparatchi#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Bo‘sh hisobot avtomatik Temporary Pause emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pause).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640).

#### CR-PAUSE-008

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Bevosita domen yo‘li, birinchi bosqich, haqiqiy Pause.

**When** aparatchi#1 domen orqali Pause, Resume va Complete qiladi.

**Then** O‘lchangan ikki alohida WIP saqlanadi. Pause va Complete chiqishlari Waiting. Birini ikkinchisi yutmaydi. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** hisobot A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pause).

Aniq dalil — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095). [Bajarildi · E01](../test-coverage/runs.md).


## SHIFT

### Smena topshirish va jismoniy rulonni yechish

**Flutter va state** · [`_runInitialWorkerHandoffFlow` · read_only_sheet.dart:3054](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3054) · [`_runInitialRollRemovalFlow` · read_only_sheet.dart:3066](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3066) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminRePauseResumedWork` · mobile_api_re_pause.dart:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L53)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:11](../../../src/http/router/mobile/admin_route_parts/production.rs#L11)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_progress_records_with_snapshot` · progress_batch_for_qr.rs:345](../../../src/core/production_map/progress_session/service_progress_parts/progress_batch_for_qr.rs#L345) · [`build_laminatsiya_worker_transition` · build_laminatsiya_worker_transition.rs:14](../../../src/core/production_map/progress_session/service_progress_parts/build_laminatsiya_worker_transition.rs#L14) · [`build_resumed_progress` · build_resumed_progress.rs:255](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L255) · [`attach_checkpoint` · re_pause.rs:62](../../../src/core/production_map/re_pause.rs#L62) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`next_queue_state` · state.rs:137](../../../src/core/production_map/queue/state.rs#L137) · [`allowed_actions_for_control` · policy.rs:61](../../../src/core/production_map/queue/policy.rs#L61) · [`queue_action_intent` · queue_action_intent.rs:54](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L54) · [`build_output_progress` · build_output_progress.rs:477](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L477) · [`attach_checkpoint` · re_pause.rs:60](../../../src/core/production_map/re_pause.rs#L60) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214) · [`assert_lamination_workflow_handoff` · service_flow.rs:3218](../../../src/core/production_map/tests/service_flow.rs#L3218) · [`roll_detached_order_can_freeze_unfreeze_and_refreeze` · order_control.rs:1356](../../../src/core/production_map/tests/order_control.rs#L1356) · [`progress_actions_pause_resume_and_complete_active_order` · tests.rs:224](../../../src/core/production_map/queue_state/tests.rs#L224)

**Yozma asos** · [`resume-re-pause` · resume-re-pause.md:18](../../../docs/resume-re-pause.md#L18)

**Bog‘liq qadam** · [Re-pause vakolati va tarix](../operations/01-sessiya.md#repause)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · worker_handoff faqat laminatsiya oqimiga tegishli. Smena ID yoki umumiy brigada ID bu qoida kaliti emas.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SHIFT-001](../operations/01-sessiya.md#cr-shift-001) | A1 → A1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SHIFT-002](../operations/01-sessiya.md#cr-shift-002) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SHIFT-003](../operations/01-sessiya.md#cr-shift-003) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SHIFT-004](../operations/01-sessiya.md#cr-shift-004) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SHIFT-005](../operations/01-sessiya.md#cr-shift-005) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SHIFT-006](../operations/01-sessiya.md#cr-shift-006) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SHIFT-007](../operations/01-sessiya.md#cr-shift-007) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SHIFT-008](../operations/01-sessiya.md#cr-shift-008) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SHIFT-009](../operations/01-sessiya.md#cr-shift-009) | A1 → A2 → A3 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SHIFT-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Xuddi shu shaxs qaytadi.

**When** aparatchi#1 worker_handoff bilan pause qiladi. aparatchi#1 shu apparatda Resume qiladi.

**Then** Berilgan shartlarda ruxsat. Qolgan rulon qayta bandlanadi. Topshirishda yangi output yo‘q. Input belgisi va session saqlanadi. Qabulda worker aparatchi#1 bo‘ladi, worker_handoff belgisi tozalanadi. Qayta pauza checkpointi o‘rniga odatdagi to‘xtash. Yoki yechib, yaroqli QR bilan qayta olish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume o‘tsa A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`assert_lamination_workflow_handoff` · service_flow.rs:3218](../../../src/core/production_map/tests/service_flow.rs#L3218).

#### CR-SHIFT-002

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Hamkasb keyingi smenada biriktirilgan, ishning ustuvorligi qaytgan.

**When** aparatchi#1 worker_handoff bilan pause qiladi. aparatchi#2 shu apparatda Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Smena vaqtini almashtirish o‘zi huquq bermaydi. Topshirishda yangi output yo‘q. Input belgisi va session saqlanadi. Qabulda worker aparatchi#2 bo‘ladi, worker_handoff belgisi tozalanadi. Qayta pauza checkpointi o‘rniga odatdagi to‘xtash. Yoki yechib, yaroqli QR bilan qayta olish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** Resume o‘tsa A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SHIFT-003

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Topshirilgan rulon apparatdan jismonan yechiladi.

**When** aparatchi#1 avval topshiradi, remove_roll_from_apparatus bilan yechadi, keyin o‘sha rulon bilan Resume qiladi.

**Then** Avval rulon apparatda va output yo‘q. Yechilganda Waiting va used_by_apparatus bo‘sh. Qayta skanda o‘sha WIP olinadi, yangi yakuniy batch yo‘q. Qayta pauza checkpointi o‘rniga odatdagi to‘xtash. Yoki yechib, yaroqli QR bilan qayta olish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume o‘tsa A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214).

#### CR-SHIFT-004

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** aparatchi#1 Cut sessiyasida worker_handoff so‘raydi. rezka_master#1 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SHIFT-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** rezka_master#1 Cut sessiyasida worker_handoff so‘raydi. aparatchi#1 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SHIFT-006

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** rezka_master#1 Cut sessiyasida worker_handoff so‘raydi. rezka_master#1 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SHIFT-007

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** rezka_master#1 Cut sessiyasida worker_handoff so‘raydi. rezka_master#2 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SHIFT-008

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. A2 fizik rulonni olib Resume qildi.

**When** aparatchi#1 oldingi identifikator bilan Re-pause qiladi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Explicit handoff uchun oddiy Resume checkpointi yaratilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A2 · **Keyin** handoff bilan Resume qilgan A2 da qoladi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SHIFT-009

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. A2 fizik rulonni olib Resume qildi.

**When** aparatchi#3 oldingi identifikator bilan Re-pause qiladi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Explicit handoff uchun oddiy Resume checkpointi yaratilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** sessiya A2 · **Keyin** handoff bilan Resume qilgan A2 da qoladi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#shift).

Yaqin test — [`laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3209](../../../src/core/production_map/tests/service_flow.rs#L3209) · [`cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` · service_flow.rs:3214](../../../src/core/production_map/tests/service_flow.rs#L3214). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## RESUME

### Oddiy Resume

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`contractValid` · mobile_api_admin_queue_models_declarations_part_01.dart:304](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart#L304) · [`tryFromJson` · mobile_api_re_pause.dart:19](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L19) · [`_workerRePauseControl` · re_pause.dart:25](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L25)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_resumed_progress` · build_resumed_progress.rs:331](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L331) · [`attach_checkpoint` · re_pause.rs:39](../../../src/core/production_map/re_pause.rs#L39) · [`validate_resume_checkpoint_tx` · re_pause.rs:20](../../../src/db/postgres_production_map/re_pause.rs#L20) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`allowed_actions_for_control` · policy.rs:40](../../../src/core/production_map/queue/policy.rs#L40) · [`allowed_actions_for_control` · policy.rs:79](../../../src/core/production_map/queue/policy.rs#L79) · [`build_resumed_progress` · build_resumed_progress.rs:24](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L24) · [`build_resumed_progress` · build_resumed_progress.rs:110](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L110) · [`queue_action_intent` · queue_action_intent.rs:34](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L34) · [`attach_checkpoint` · re_pause.rs:83](../../../src/core/production_map/re_pause.rs#L83) · [`put_order_run_session_tx` · helpers.rs:82](../../../src/db/postgres_production_map/progress/helpers.rs#L82) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:468](../../../src/core/production_map/queue/execution.rs#L468) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389) · [`rezka_resume_preserves_output_frames_and_the_scanned_input_wip` · service_flow.rs:3766](../../../src/core/production_map/tests/service_flow.rs#L3766) · [`resume_without_resumable_wip_keeps_queue_paused` · service_flow.rs:4050](../../../src/core/production_map/tests/service_flow.rs#L4050) · [`test · re-pause decodes the Rezka master and matches both role and ref` · resume_re_pause_api_test.dart:57](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart#L57)

**Yozma asos** · [`resume-re-pause` · resume-re-pause.md:13](../../../docs/resume-re-pause.md#L13)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-RESUME-001](../operations/01-sessiya.md#cr-resume-001) | A1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RESUME-002](../operations/01-sessiya.md#cr-resume-002) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESUME-003](../operations/01-sessiya.md#cr-resume-003) | A1 → A2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESUME-004](../operations/01-sessiya.md#cr-resume-004) | R1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-005](../operations/01-sessiya.md#cr-resume-005) | R1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-006](../operations/01-sessiya.md#cr-resume-006) | R1 → R2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-007](../operations/01-sessiya.md#cr-resume-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-008](../operations/01-sessiya.md#cr-resume-008) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-009](../operations/01-sessiya.md#cr-resume-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-010](../operations/01-sessiya.md#cr-resume-010) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-011](../operations/01-sessiya.md#cr-resume-011) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-012](../operations/01-sessiya.md#cr-resume-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-013](../operations/01-sessiya.md#cr-resume-013) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-014](../operations/01-sessiya.md#cr-resume-014) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-015](../operations/01-sessiya.md#cr-resume-015) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-016](../operations/01-sessiya.md#cr-resume-016) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-017](../operations/01-sessiya.md#cr-resume-017) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-018](../operations/01-sessiya.md#cr-resume-018) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESUME-019](../operations/01-sessiya.md#cr-resume-019) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |

#### CR-RESUME-001

**aparatchi#1 → rezka_master#1** · P0 · COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Aparatchidan masterga.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Mos role va ref nazoratda. In_progress va active. Shu session_id dagi worker_role va worker_ref rezka_master#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#resume).

Aniq dalil — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453).

#### CR-RESUME-002

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Ikkala operator ham aparatchi.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Bosma uchun o‘xshash test bor, Cut alohida. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389).

#### CR-RESUME-003

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Ikkala operator ham aparatchi.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** Bosma uchun o‘xshash test bor, Cut alohida. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#2 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389).

#### CR-RESUME-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Rezka masteridan ish olinadi.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Ikki rol ham checkpoint shartida aniq sanalgan. Tarixiy patch joriy test emas. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-005

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Rezka masteridan ish olinadi.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Ikki rol ham checkpoint shartida aniq sanalgan. Tarixiy patch joriy test emas. In_progress va active. Shu session_id dagi worker_role va worker_ref rezka_master#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Rezka masteridan ish olinadi.

**When** rezka_master#2 shu order va apparatni QR siz davom ettiradi.

**Then** Ikki rol ham checkpoint shartida aniq sanalgan. Tarixiy patch joriy test emas. In_progress va active. Shu session_id dagi worker_role va worker_ref rezka_master#2 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-007

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-008

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-010

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-011

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-012

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** rezka_master#2 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-013

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-014

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-015

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-016

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-017

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-018

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** rezka_master#2 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#resume).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESUME-019

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Bosma, ilgari A1 qayta pauza qilgan.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** A2 yangi control egasi. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#2 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#resume).

Aniq dalil — [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389).


## REPAUSE

### Re-pause vakolati va tarix

**Flutter va state** · [`adminRePauseResumedWork` · mobile_api_re_pause.dart:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L53) · [`_workerRePauseControl` · re_pause.dart:25](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L25) · [`belongsTo` · mobile_api_re_pause.dart:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L32) · [`_runWorkerRePause` · re_pause.dart:31](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L31) · [`adminRePauseResumedWork` · mobile_api_re_pause.dart:38](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L38)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/re-pause`

**Router** · [`production_routes` · production.rs:11](../../../src/http/router/mobile/admin_route_parts/production.rs#L11)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`attach_checkpoint` · re_pause.rs:51](../../../src/core/production_map/re_pause.rs#L51) · [`restore` · re_pause.rs:134](../../../src/core/production_map/re_pause.rs#L134) · [`re_pause` · re_pause.rs:72](../../../src/db/postgres_production_map/re_pause.rs#L72) · [`re_pause` · re_pause.rs:112](../../../src/db/postgres_production_map/re_pause.rs#L112) · [`production_map_re_pause` · re_pause.rs:11](../../../src/http/handlers/admin/production_maps/re_pause.rs#L11) · [`checkpoint` · re_pause.rs:112](../../../src/core/production_map/re_pause.rs#L112) · [`restore` · re_pause.rs:126](../../../src/core/production_map/re_pause.rs#L126) · [`cancellation_write` · re_pause.rs:160](../../../src/core/production_map/re_pause.rs#L160) · [`re_pause_resumed_work` · re_pause.rs:221](../../../src/core/production_map/re_pause.rs#L221) · [`re_pause` · re_pause.rs:77](../../../src/db/postgres_production_map/re_pause.rs#L77) · [`re_pause` · re_pause.rs:114](../../../src/db/postgres_production_map/re_pause.rs#L114) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:468](../../../src/core/production_map/queue/execution.rs#L468) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389) · [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584) · [`re_pause_http_authorizes_worker_and_rejects_client_metrics` · resume_re_pause.rs:686](../../../tests/resume_re_pause.rs#L686) · [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325) · [`re_pause_and_output_race_commits_exactly_one_effect` · resume_re_pause.rs:653](../../../tests/resume_re_pause.rs#L653) · [`test · re-pause command sends only identity and the expected resume` · resume_re_pause_api_test.dart:82](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart#L82)

**Yozma asos** · [`resume-re-pause` · resume-re-pause.md:13](../../../docs/resume-re-pause.md#L13) · [`resume-re-pause` · resume-re-pause.md:25](../../../docs/resume-re-pause.md#L25)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REPAUSE-001](../operations/01-sessiya.md#cr-repause-001) | A1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REPAUSE-002](../operations/01-sessiya.md#cr-repause-002) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-003](../operations/01-sessiya.md#cr-repause-003) | A1 → A2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-004](../operations/01-sessiya.md#cr-repause-004) | R1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-005](../operations/01-sessiya.md#cr-repause-005) | R1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-006](../operations/01-sessiya.md#cr-repause-006) | R1 → R2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-007](../operations/01-sessiya.md#cr-repause-007) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REPAUSE-008](../operations/01-sessiya.md#cr-repause-008) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REPAUSE-009](../operations/01-sessiya.md#cr-repause-009) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-010](../operations/01-sessiya.md#cr-repause-010) | A1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-011](../operations/01-sessiya.md#cr-repause-011) | R1 → A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-012](../operations/01-sessiya.md#cr-repause-012) | R1 → R2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-013](../operations/01-sessiya.md#cr-repause-013) | A1 → A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-014](../operations/01-sessiya.md#cr-repause-014) | A1 → A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-015](../operations/01-sessiya.md#cr-repause-015) | A1 → A2 → A3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-016](../operations/01-sessiya.md#cr-repause-016) | A1 → A2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-017](../operations/01-sessiya.md#cr-repause-017) | A1 → R1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-018](../operations/01-sessiya.md#cr-repause-018) | A1 → R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-019](../operations/01-sessiya.md#cr-repause-019) | R1 → A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-020](../operations/01-sessiya.md#cr-repause-020) | R1 → A1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-021](../operations/01-sessiya.md#cr-repause-021) | R1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-022](../operations/01-sessiya.md#cr-repause-022) | R1 → R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-023](../operations/01-sessiya.md#cr-repause-023) | R1 → R2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-024](../operations/01-sessiya.md#cr-repause-024) | R1 → R2 → R3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-025](../operations/01-sessiya.md#cr-repause-025) | A1 → R1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-REPAUSE-026](../operations/01-sessiya.md#cr-repause-026) | A1 → A2 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-REPAUSE-027](../operations/01-sessiya.md#cr-repause-027) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPAUSE-028](../operations/01-sessiya.md#cr-repause-028) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPAUSE-029](../operations/01-sessiya.md#cr-repause-029) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPAUSE-030](../operations/01-sessiya.md#cr-repause-030) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPAUSE-031](../operations/01-sessiya.md#cr-repause-031) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPAUSE-032](../operations/01-sessiya.md#cr-repause-032) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPAUSE-033](../operations/01-sessiya.md#cr-repause-033) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-034](../operations/01-sessiya.md#cr-repause-034) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-035](../operations/01-sessiya.md#cr-repause-035) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-036](../operations/01-sessiya.md#cr-repause-036) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-037](../operations/01-sessiya.md#cr-repause-037) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-038](../operations/01-sessiya.md#cr-repause-038) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-039](../operations/01-sessiya.md#cr-repause-039) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-040](../operations/01-sessiya.md#cr-repause-040) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-041](../operations/01-sessiya.md#cr-repause-041) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-042](../operations/01-sessiya.md#cr-repause-042) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-043](../operations/01-sessiya.md#cr-repause-043) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-044](../operations/01-sessiya.md#cr-repause-044) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-045](../operations/01-sessiya.md#cr-repause-045) | A1 → A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-046](../operations/01-sessiya.md#cr-repause-046) | A1 → A2 → A2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-047](../operations/01-sessiya.md#cr-repause-047) | A1 → R1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-048](../operations/01-sessiya.md#cr-repause-048) | R1 → A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-049](../operations/01-sessiya.md#cr-repause-049) | R1 → R1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-050](../operations/01-sessiya.md#cr-repause-050) | R1 → R2 → R2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-051](../operations/01-sessiya.md#cr-repause-051) | A1 → A1 | CONDITIONAL | CONDITIONAL | CONDITIONAL | UNKNOWN | COVERED |
| [CR-REPAUSE-052](../operations/01-sessiya.md#cr-repause-052) | A1 → A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-053](../operations/01-sessiya.md#cr-repause-053) | A1 → A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-054](../operations/01-sessiya.md#cr-repause-054) | A1 → A2 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-055](../operations/01-sessiya.md#cr-repause-055) | A1 → A2 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-056](../operations/01-sessiya.md#cr-repause-056) | A1 → R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-057](../operations/01-sessiya.md#cr-repause-057) | A1 → R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-058](../operations/01-sessiya.md#cr-repause-058) | R1 → A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-059](../operations/01-sessiya.md#cr-repause-059) | R1 → A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-060](../operations/01-sessiya.md#cr-repause-060) | R1 → R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-061](../operations/01-sessiya.md#cr-repause-061) | R1 → R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-062](../operations/01-sessiya.md#cr-repause-062) | R1 → R2 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPAUSE-063](../operations/01-sessiya.md#cr-repause-063) | R1 → R2 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REPAUSE-001

**aparatchi#1 → rezka_master#1** · P0 · COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** A1 → R1 qamralgan. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi rezka_master#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, rezka_master#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi R1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** sessiya R1, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repause).

Aniq dalil — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453).

#### CR-REPAUSE-002

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi aparatchi#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, aparatchi#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi A1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** sessiya A1, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-003

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi aparatchi#2 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, aparatchi#2 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi A2 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** sessiya A2, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi aparatchi#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, aparatchi#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi A1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** sessiya A1, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-005

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi rezka_master#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, rezka_master#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi R1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** sessiya R1, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi rezka_master#2 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, rezka_master#2 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi R2 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** sessiya R2, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-007

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Bosma uskunasidagi xuddi shu ketma-ketlik.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Bir vaqtning o‘zida ikki chaqiriqda bitta hodisa. RollDetached, session ID va batchlar o‘zgarmaydi. Bitta kvitansiya. Jurnalda Resume va Re-pause haqiqiy ijrochi A1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** sessiya A1, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repause).

Aniq dalil — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325).

#### CR-REPAUSE-008

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Bosma uskunasida ikki aparatchi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Yangi ijrochi ikkala hodisada qayd etiladi. Pauza payload tiklanadi. Session A2 da, oldingi batchlar saqlanadi. Jurnalda Resume va Re-pause haqiqiy ijrochi A2 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** sessiya A2, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repause).

Aniq dalil — [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389).

#### CR-REPAUSE-009

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** aparatchi#1 endi Resume egasi emas. Sessiya aparatchi#2 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-010

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** aparatchi#1 endi Resume egasi emas. Sessiya rezka_master#1 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-011

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** rezka_master#1 endi Resume egasi emas. Sessiya aparatchi#1 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-012

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** rezka_master#1 endi Resume egasi emas. Sessiya rezka_master#2 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi R2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-013

**aparatchi#1 → aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-014

**aparatchi#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-015

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#3 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A3 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-016

**aparatchi#1 → aparatchi#2 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-017

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-018

**aparatchi#1 → rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-019

**rezka_master#1 → aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-020

**rezka_master#1 → aparatchi#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-021

**rezka_master#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-022

**rezka_master#1 → rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-023

**rezka_master#1 → rezka_master#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-024

**rezka_master#1 → rezka_master#2 → rezka_master#3** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#3 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R3 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-025

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. A2 ning ref satri R1 bilan teng qilib sinovdan o‘tkaziladi, roli boshqa.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Rol ham solishtiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repause).

Aniq dalil — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453).

#### CR-REPAUSE-026

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Bosma, A1 oldingi egasi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** A1 ning so‘rovidan so‘ng A2 o‘zi bajara oladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repause).

Aniq dalil — [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389).

#### CR-REPAUSE-027

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584).

#### CR-REPAUSE-028

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584).

#### CR-REPAUSE-029

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584).

#### CR-REPAUSE-030

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584).

#### CR-REPAUSE-031

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584).

#### CR-REPAUSE-032

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584).

#### CR-REPAUSE-033

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** aparatchi#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-034

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** aparatchi#2 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-035

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** rezka_master#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-036

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** aparatchi#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-037

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** rezka_master#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-038

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** rezka_master#2 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-039

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-040

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-041

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-042

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-043

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-044

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-045

**aparatchi#1 → aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. aparatchi#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** aparatchi#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi receipt A1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-046

**aparatchi#1 → aparatchi#2 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. aparatchi#2 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** aparatchi#2 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** A2 · **Avval** oldingi receipt A2, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-047

**aparatchi#1 → rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. rezka_master#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** rezka_master#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** R1 · **Avval** oldingi receipt R1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-048

**rezka_master#1 → aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. aparatchi#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** aparatchi#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi receipt A1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-049

**rezka_master#1 → rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. rezka_master#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** rezka_master#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** R1 · **Avval** oldingi receipt R1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-050

**rezka_master#1 → rezka_master#2 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. rezka_master#2 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** rezka_master#2 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** R2 · **Avval** oldingi receipt R2, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-051

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Bosma. Bir vaqtda bir xil sessionga output va Re-pause keldi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Faqat biri commit bo‘lishi mumkin. Yutgan chaqiriq holati va batch soni mos. Ikkinchisi qisman yozuv qoldirmaydi. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** shart bajarilsa sessiya A1, avvalgi output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repause).

Aniq dalil — [`re_pause_and_output_race_commits_exactly_one_effect` · resume_re_pause.rs:653](../../../tests/resume_re_pause.rs#L653).

#### CR-REPAUSE-052

**aparatchi#1 → aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-053

**aparatchi#1 → aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-054

**aparatchi#1 → aparatchi#2 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-055

**aparatchi#1 → aparatchi#2 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-056

**aparatchi#1 → rezka_master#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-057

**aparatchi#1 → rezka_master#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-058

**rezka_master#1 → aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-059

**rezka_master#1 → aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-060

**rezka_master#1 → rezka_master#1 → brigader#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-061

**rezka_master#1 → rezka_master#1 → admin#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-062

**rezka_master#1 → rezka_master#2 → brigader#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPAUSE-063

**rezka_master#1 → rezka_master#2 → admin#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. resume-re-pause. [Yo‘l va funksiyalar](#repause).

Yaqin test — [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TEMP

### Temporary Pause

**Flutter va state** · [`adminTemporarilyPauseWork` · mobile_api_temporary_pause.dart:49](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_temporary_pause.dart#L49) · [`_eligibleWorkerTemporaryPause` · temporary_pause.dart:4](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L4) · [`_runWorkerTemporaryPause` · temporary_pause.dart:51](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L51) · [`adminTemporarilyPauseWork` · mobile_api_temporary_pause.dart:29](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_temporary_pause.dart#L29) · [`tryFromJson` · mobile_api_temporary_pause.dart:10](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_temporary_pause.dart#L10) · [`adminTemporarilyPauseWork` · mobile_api_temporary_pause.dart:56](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_temporary_pause.dart#L56) · [`_runWorkerTemporaryPause` · temporary_pause.dart:64](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L64) · [`_runWorkerTemporaryPause` · temporary_pause.dart:99](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L99)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Router** · [`production_routes` · production.rs:12](../../../src/http/router/mobile/admin_route_parts/production.rs#L12)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`suspension_write` · temporary_pause.rs:150](../../../src/core/production_map/temporary_pause.rs#L150) · [`execute` · temporary_pause.rs:54](../../../src/db/postgres_production_map/temporary_pause.rs#L54) · [`production_map_temporary_pause` · temporary_pause.rs:12](../../../src/http/handlers/admin/production_maps/temporary_pause.rs#L12) · [`control` · temporary_pause.rs:18](../../../src/core/production_map/temporary_pause.rs#L18) · [`valid_actor` · temporary_pause.rs:131](../../../src/core/production_map/temporary_pause.rs#L131) · [`production_map_temporary_pause` · temporary_pause.rs:35](../../../src/http/handlers/admin/production_maps/temporary_pause.rs#L35) · [`execute` · temporary_pause.rs:31](../../../src/db/postgres_production_map/temporary_pause.rs#L31) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702) · [`temporary_pause_http_checks_assignment_and_rejects_measurements` · temporary_pause_postgres.rs:641](../../../tests/temporary_pause_postgres.rs#L641) · [`test · temporary pause sends session authority without output or print data` · temporary_pause_api_test.dart:122](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L122) · [`test · temporary pause lost response never retries the write` · temporary_pause_api_test.dart:159](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L159) · [`test · temporary pause ignores completion after scope changes, server=$switchServer` · temporary_pause_api_test.dart:192](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L192) · [`test · temporary pause rejects training and demo locally` · temporary_pause_api_test.dart:170](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L170)

**Yozma asos** · [`temporary-order-pause` · temporary-order-pause.md:3](../../../docs/temporary-order-pause.md#L3) · [`temporary-order-pause` · temporary-order-pause.md:10](../../../docs/temporary-order-pause.md#L10)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TEMP-001](../operations/01-sessiya.md#cr-temp-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TEMP-002](../operations/01-sessiya.md#cr-temp-002) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TEMP-003](../operations/01-sessiya.md#cr-temp-003) | A1 → A2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-004](../operations/01-sessiya.md#cr-temp-004) | R1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-005](../operations/01-sessiya.md#cr-temp-005) | R1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-006](../operations/01-sessiya.md#cr-temp-006) | R1 → R2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-007](../operations/01-sessiya.md#cr-temp-007) | A1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-008](../operations/01-sessiya.md#cr-temp-008) | A1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TEMP-009](../operations/01-sessiya.md#cr-temp-009) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TEMP-010](../operations/01-sessiya.md#cr-temp-010) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMP-011](../operations/01-sessiya.md#cr-temp-011) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMP-012](../operations/01-sessiya.md#cr-temp-012) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMP-013](../operations/01-sessiya.md#cr-temp-013) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMP-014](../operations/01-sessiya.md#cr-temp-014) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMP-015](../operations/01-sessiya.md#cr-temp-015) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMP-016](../operations/01-sessiya.md#cr-temp-016) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-017](../operations/01-sessiya.md#cr-temp-017) | A1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-018](../operations/01-sessiya.md#cr-temp-018) | R1 → A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-019](../operations/01-sessiya.md#cr-temp-019) | R1 → R2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-020](../operations/01-sessiya.md#cr-temp-020) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-021](../operations/01-sessiya.md#cr-temp-021) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-022](../operations/01-sessiya.md#cr-temp-022) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-023](../operations/01-sessiya.md#cr-temp-023) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-024](../operations/01-sessiya.md#cr-temp-024) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-025](../operations/01-sessiya.md#cr-temp-025) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMP-026](../operations/01-sessiya.md#cr-temp-026) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-TEMP-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. Qisman yozilgan kadrli kirim.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Mavjud sikl qayta ochilganda ham o‘sha input qoladi. Queue va jadval paused. Sessiya egasi aparatchi#1 da, stop hodisasi aparatchi#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1, stop A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#temp).

Aniq dalil — [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). [Bajarildi · E00](../test-coverage/runs.md).

#### CR-TEMP-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Bosma, A2 biriktirilgan o‘rinbosar.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** A1 egasi sifatida qoladi. Audit actor A2. Queue va jadval paused. Sessiya egasi aparatchi#1 da, stop hodisasi aparatchi#2 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A1, stop A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#temp).

Aniq dalil — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). [Bajarildi · E00](../test-coverage/runs.md).

#### CR-TEMP-003

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi aparatchi#1 da, stop hodisasi aparatchi#2 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A1, stop A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-004

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi rezka_master#1 da, stop hodisasi rezka_master#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1, stop R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi rezka_master#1 da, stop hodisasi aparatchi#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya R1, stop A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** rezka_master#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi rezka_master#1 da, stop hodisasi rezka_master#2 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R1, stop R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-007

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi aparatchi#1 da, stop hodisasi rezka_master#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya A1, stop R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-008

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. D1 administrator, shu ID yuboriladi.

**When** admin#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Operator roli zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#temp).

Aniq dalil — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). [Bajarildi · E00](../test-coverage/runs.md).

#### CR-TEMP-009

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Doira bo‘shagan, token yangidek ko‘rinadi.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Status Active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#temp).

Aniq dalil — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). [Bajarildi · E00](../test-coverage/runs.md).

#### CR-TEMP-010

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_rejects_stale_tokens_and_stale_prepared_resumes` · temporary_pause_postgres.rs:566](../../../tests/temporary_pause_postgres.rs#L566) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).

#### CR-TEMP-011

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_rejects_stale_tokens_and_stale_prepared_resumes` · temporary_pause_postgres.rs:566](../../../tests/temporary_pause_postgres.rs#L566) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).

#### CR-TEMP-012

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_rejects_stale_tokens_and_stale_prepared_resumes` · temporary_pause_postgres.rs:566](../../../tests/temporary_pause_postgres.rs#L566) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).

#### CR-TEMP-013

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_rejects_stale_tokens_and_stale_prepared_resumes` · temporary_pause_postgres.rs:566](../../../tests/temporary_pause_postgres.rs#L566) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).

#### CR-TEMP-014

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_rejects_stale_tokens_and_stale_prepared_resumes` · temporary_pause_postgres.rs:566](../../../tests/temporary_pause_postgres.rs#L566) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).

#### CR-TEMP-015

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** rezka_master#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_rejects_stale_tokens_and_stale_prepared_resumes` · temporary_pause_postgres.rs:566](../../../tests/temporary_pause_postgres.rs#L566) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).

#### CR-TEMP-016

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** aparatchi#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan aparatchi#2. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1, stop A2 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_persists_one_receipt_and_resumes_the_same_unfinished_roll` · temporary_pause_postgres.rs:279](../../../tests/temporary_pause_postgres.rs#L279). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-017

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** aparatchi#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan rezka_master#1. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1, stop R1 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_persists_one_receipt_and_resumes_the_same_unfinished_roll` · temporary_pause_postgres.rs:279](../../../tests/temporary_pause_postgres.rs#L279). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-018

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** rezka_master#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan aparatchi#1. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1, stop A1 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_persists_one_receipt_and_resumes_the_same_unfinished_roll` · temporary_pause_postgres.rs:279](../../../tests/temporary_pause_postgres.rs#L279). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-019

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** rezka_master#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan rezka_master#2. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1, stop R2 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_persists_one_receipt_and_resumes_the_same_unfinished_roll` · temporary_pause_postgres.rs:279](../../../tests/temporary_pause_postgres.rs#L279). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-020

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-021

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-022

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-023

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-024

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-025

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** rezka_master#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMP-026

**rezka_master#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. R1 ning faol Cut sessiyasi. D1 ayni tokenni biladi, lekin operator emas.

**When** admin#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Temporary Pause operator uchun. Administratorning Freeze so‘rovi alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/temporary-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#temp).

Yaqin test — [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520).


## TEMPRESUME

### Vaqtinchalik pauzadan qaytish

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`tryFromJson` · mobile_api_temporary_pause.dart:10](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_temporary_pause.dart#L10) · [`_runWorkerTemporaryPause` · temporary_pause.dart:99](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L99) · [`adminRePauseResumedWork` · mobile_api_re_pause.dart:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L53)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:11](../../../src/http/router/mobile/admin_route_parts/production.rs#L11)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_resumed_progress` · build_resumed_progress.rs:17](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L17) · [`resume` · temporary_pause.rs:264](../../../src/core/production_map/temporary_pause.rs#L264) · [`validate_write_tx` · temporary_pause.rs:205](../../../src/db/postgres_production_map/temporary_pause.rs#L205) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`resume` · temporary_pause.rs:249](../../../src/core/production_map/temporary_pause.rs#L249) · [`validate_write_tx` · temporary_pause.rs:90](../../../src/db/postgres_production_map/temporary_pause.rs#L90) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702) · [`urgent_order_output_does_not_close_or_restart_the_temporarily_removed_roll` · temporary_pause.rs:206](../../../tests/temporary_pause.rs#L206) · [`moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move` · temporary_pause.rs:375](../../../tests/temporary_pause.rs#L375) · [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763)

**Yozma asos** · [`temporary-order-pause` · temporary-order-pause.md:10](../../../docs/temporary-order-pause.md#L10)

**Bog‘liq qadam** · [Re-pause vakolati va tarix](../operations/01-sessiya.md#repause)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TEMPRESUME-001](../operations/01-sessiya.md#cr-tempresume-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TEMPRESUME-002](../operations/01-sessiya.md#cr-tempresume-002) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-003](../operations/01-sessiya.md#cr-tempresume-003) | A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-004](../operations/01-sessiya.md#cr-tempresume-004) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-005](../operations/01-sessiya.md#cr-tempresume-005) | R1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-006](../operations/01-sessiya.md#cr-tempresume-006) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-007](../operations/01-sessiya.md#cr-tempresume-007) | A1 → A2 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-008](../operations/01-sessiya.md#cr-tempresume-008) | A1 → R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-009](../operations/01-sessiya.md#cr-tempresume-009) | R1 → A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-010](../operations/01-sessiya.md#cr-tempresume-010) | R1 → R2 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-011](../operations/01-sessiya.md#cr-tempresume-011) | A1 → A2 → A3 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-012](../operations/01-sessiya.md#cr-tempresume-012) | A1 → A2 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-013](../operations/01-sessiya.md#cr-tempresume-013) | A1 → R1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-014](../operations/01-sessiya.md#cr-tempresume-014) | A1 → R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-015](../operations/01-sessiya.md#cr-tempresume-015) | R1 → A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-016](../operations/01-sessiya.md#cr-tempresume-016) | R1 → A1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-017](../operations/01-sessiya.md#cr-tempresume-017) | R1 → R2 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-018](../operations/01-sessiya.md#cr-tempresume-018) | R1 → R2 → R3 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-019](../operations/01-sessiya.md#cr-tempresume-019) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-020](../operations/01-sessiya.md#cr-tempresume-020) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-021](../operations/01-sessiya.md#cr-tempresume-021) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-022](../operations/01-sessiya.md#cr-tempresume-022) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-023](../operations/01-sessiya.md#cr-tempresume-023) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-024](../operations/01-sessiya.md#cr-tempresume-024) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-025](../operations/01-sessiya.md#cr-tempresume-025) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMPRESUME-026](../operations/01-sessiya.md#cr-tempresume-026) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMPRESUME-027](../operations/01-sessiya.md#cr-tempresume-027) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMPRESUME-028](../operations/01-sessiya.md#cr-tempresume-028) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMPRESUME-029](../operations/01-sessiya.md#cr-tempresume-029) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMPRESUME-030](../operations/01-sessiya.md#cr-tempresume-030) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEMPRESUME-031](../operations/01-sessiya.md#cr-tempresume-031) | A1 → A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-032](../operations/01-sessiya.md#cr-tempresume-032) | A1 → A2 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-033](../operations/01-sessiya.md#cr-tempresume-033) | A1 → R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-034](../operations/01-sessiya.md#cr-tempresume-034) | R1 → A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-035](../operations/01-sessiya.md#cr-tempresume-035) | R1 → R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEMPRESUME-036](../operations/01-sessiya.md#cr-tempresume-036) | R1 → R2 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TEMPRESUME-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ketma-ket ikkita vaqtinchalik to‘xtash.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Ikkinchi token boshqa va eski sikl davom etadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#tempresume).

Aniq dalil — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640). [Bajarildi · E00](../test-coverage/runs.md).

#### CR-TEMPRESUME-002

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator aparatchi#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-003

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-005

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator rezka_master#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-007

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#2 shu ishni vaqtincha yechgan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-008

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#1 shu ishni vaqtincha yechgan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-009

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#1 shu ishni vaqtincha yechgan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-010

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#2 shu ishni vaqtincha yechgan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-011

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#2 shu ishni vaqtincha yechgan.

**When** aparatchi#3 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#3, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A3 · **Avval** sessiya A1 · **Keyin** sessiya A3.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-012

**aparatchi#1 → aparatchi#2 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#2 shu ishni vaqtincha yechgan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-013

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#1 shu ishni vaqtincha yechgan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-014

**aparatchi#1 → rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#1 shu ishni vaqtincha yechgan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R2 · **Avval** sessiya A1 · **Keyin** sessiya R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-015

**rezka_master#1 → aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#1 shu ishni vaqtincha yechgan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A2 · **Avval** sessiya R1 · **Keyin** sessiya A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-016

**rezka_master#1 → aparatchi#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#1 shu ishni vaqtincha yechgan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-017

**rezka_master#1 → rezka_master#2 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#2 shu ishni vaqtincha yechgan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-018

**rezka_master#1 → rezka_master#2 → rezka_master#3** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#2 shu ishni vaqtincha yechgan.

**When** rezka_master#3 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#3, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R3 · **Avval** sessiya R1 · **Keyin** sessiya R3.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-019

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** aparatchi#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-020

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** aparatchi#2 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-021

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** rezka_master#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-022

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** aparatchi#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-023

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** rezka_master#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-024

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** rezka_master#2 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` · temporary_pause.rs:640](../../../tests/temporary_pause.rs#L640) · [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` · temporary_pause.rs:702](../../../tests/temporary_pause.rs#L702). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-025

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763).

#### CR-TEMPRESUME-026

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763).

#### CR-TEMPRESUME-027

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763).

#### CR-TEMPRESUME-028

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763).

#### CR-TEMPRESUME-029

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763).

#### CR-TEMPRESUME-030

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` · temporary_pause_postgres.rs:763](../../../tests/temporary_pause_postgres.rs#L763).

#### CR-TEMPRESUME-031

**aparatchi#1 → aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. aparatchi#1 vaqtinchalik pauzadan qaytgan.

**When** aparatchi#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-032

**aparatchi#1 → aparatchi#2 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. aparatchi#2 vaqtinchalik pauzadan qaytgan.

**When** aparatchi#2 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A2 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-033

**aparatchi#1 → rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. rezka_master#1 vaqtinchalik pauzadan qaytgan.

**When** rezka_master#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-034

**rezka_master#1 → aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. aparatchi#1 vaqtinchalik pauzadan qaytgan.

**When** aparatchi#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-035

**rezka_master#1 → rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. rezka_master#1 vaqtinchalik pauzadan qaytgan.

**When** rezka_master#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEMPRESUME-036

**rezka_master#1 → rezka_master#2 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. rezka_master#2 vaqtinchalik pauzadan qaytgan.

**When** rezka_master#2 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R2 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/re-pause`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. temporary-order-pause. [Yo‘l va funksiyalar](#tempresume).

Yaqin test — [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` · temporary_pause.rs:796](../../../tests/temporary_pause.rs#L796). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CANCEL

### Tegilmagan Startni bekor qilish

**Flutter va state** · [`adminCancelStartedWork` · mobile_api_cancel_start.dart:66](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_cancel_start.dart#L66) · [`_workerCancelStartControl` · cancel_start.dart:16](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L16) · [`_runWorkerCancelStart` · cancel_start.dart:36](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L36) · [`adminCancelStartedWork` · mobile_api_cancel_start.dart:42](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_cancel_start.dart#L42) · [`rezkaMasterSaveOrderSettings` · mobile_api_rezka_master.dart:52](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L52)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Router** · [`production_routes` · production.rs:13](../../../src/http/router/mobile/admin_route_parts/production.rs#L13)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`build_started_progress` · build_started_progress.rs:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) · [`before_start_tx` · checkpoint.rs:137](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L137) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`execute` · cancel_start.rs:230](../../../src/db/postgres_production_map/cancel_start.rs#L230) · [`production_map_cancel_start` · cancel_start.rs:12](../../../src/http/handlers/admin/production_maps/cancel_start.rs#L12) · [`control` · cancel_start.rs:27](../../../src/core/production_map/cancel_start.rs#L27) · [`cancel_started_work` · cancel_start.rs:66](../../../src/core/production_map/cancel_start.rs#L66) · [`execute` · cancel_start.rs:194](../../../src/db/postgres_production_map/cancel_start.rs#L194) · [`execute` · cancel_start.rs:262](../../../src/db/postgres_production_map/cancel_start.rs#L262) · [`execute` · cancel_start.rs:306](../../../src/db/postgres_production_map/cancel_start.rs#L306) · [`map_matches_checkpoint` · cancel_start.rs:23](../../../src/db/postgres_production_map/cancel_start.rs#L23) · [`selective_overlay` · cancel_start.rs:78](../../../src/db/postgres_production_map/cancel_start.rs#L78) · [`project` · scanned_wip.rs:440](../../../src/db/postgres_production_map/scanned_wip.rs#L440) · [`before_start_tx` · checkpoint.rs:127](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L127) · [`restore` · checkpoint.rs:283](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L283) · [`execute` · cancel_start.rs:280](../../../src/db/postgres_production_map/cancel_start.rs#L280) · [`record_material_return` · cancel_start.rs:342](../../../src/db/postgres_production_map/cancel_start.rs#L342) · [`queue_action_actor` · ambiguous_raw_material_apparatuses.rs:27](../../../src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs#L27) · [`control` · cancel_start.rs:32](../../../src/core/production_map/cancel_start.rs#L32) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:466](../../../src/core/production_map/queue/execution.rs#L466) · [`production_map_cancel_start` · cancel_start.rs:19](../../../src/http/handlers/admin/production_maps/cancel_start.rs#L19) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:367](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L367) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:368](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L368)

**Yaqin testlar** · [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304) · [`endpoint_requires_worker_authority_and_rejects_client_metrics` · http.rs:16](../../../tests/cancel_start/http.rs#L16) · [`test · another worker cannot submit the checkpoint` · cancel_start_api_test.dart:103](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L103) · [`test · late success cannot cross an account change` · cancel_start_api_test.dart:109](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L109) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96) · [`postgres_flexo_lak_confirms_only_current_rolls_once` · wip_route_tests.rs:384](../../../src/db/postgres_production_map/wip_route_tests.rs#L384) · [`raw_material_claims_restore_atomically_and_repeat_usage_is_audited` · resources.rs:99](../../../tests/cancel_start/resources.rs#L99) · [`opening_wip_keeps_its_original_label_quantity_and_history` · resources.rs:186](../../../tests/cancel_start/resources.rs#L186) · [`scanned_wip_opening_input_returns_original_qr_quantity_and_intake` · scanned_wip.rs:5](../../../tests/cancel_start/scanned_wip.rs#L5)

**Yozma asos** · [`cancel-start` · cancel-start.md:3](../../../docs/cancel-start.md#L3) · [`cancel-start` · cancel-start.md:19](../../../docs/cancel-start.md#L19)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CANCEL-001](../operations/01-sessiya.md#cr-cancel-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CANCEL-002](../operations/01-sessiya.md#cr-cancel-002) | A1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CANCEL-003](../operations/01-sessiya.md#cr-cancel-003) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CANCEL-004](../operations/01-sessiya.md#cr-cancel-004) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CANCEL-005](../operations/01-sessiya.md#cr-cancel-005) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CANCEL-006](../operations/01-sessiya.md#cr-cancel-006) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CANCEL-007](../operations/01-sessiya.md#cr-cancel-007) | A1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CANCEL-008](../operations/01-sessiya.md#cr-cancel-008) | A1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CANCEL-009](../operations/01-sessiya.md#cr-cancel-009) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CANCEL-010](../operations/01-sessiya.md#cr-cancel-010) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CANCEL-011](../operations/01-sessiya.md#cr-cancel-011) | A1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CANCEL-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. PG checkpoint olingan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Ikki marta yuborish bitta cancel event beradi. Sessiya olib tashlanadi. WIP Waiting, eski QR, miqdor, joy va lineage saqlanadi. Queue va rezerv oldingi holatda. Start va cancel_start auditi saqlanadi. O‘sha QR yana ishlatilishi mumkin. Oldingi kvitansiya yangi ishga ta’sir qilmaydi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** faol sessiya yo‘q, audit A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cancel).

Aniq dalil — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226).

#### CR-CANCEL-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. A2 ham biriktirilgan.

**When** aparatchi#2 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Worker ref boshqa. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cancel).

Aniq dalil — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226).

#### CR-CANCEL-003

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Qaytaruvchi boshqa egadir.

**When** rezka_master#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshqa ref muallif emas. R boshlaganida qo‘shimcha ravishda checkpoint yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. cancel-start. [Yo‘l va funksiyalar](#cancel).

Yaqin test — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CANCEL-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Qaytaruvchi boshqa egadir.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshqa ref muallif emas. R boshlaganida qo‘shimcha ravishda checkpoint yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. cancel-start. [Yo‘l va funksiyalar](#cancel).

Yaqin test — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CANCEL-005

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Qaytaruvchi boshqa egadir.

**When** rezka_master#2 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshqa ref muallif emas. R boshlaganida qo‘shimcha ravishda checkpoint yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. cancel-start. [Yo‘l va funksiyalar](#cancel).

Yaqin test — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CANCEL-006

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F1](../inconsistencies/README.md#f1) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Master o‘zining ishlatilmagan kirimini qaytaradi.

**When** rezka_master#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Biznes qarori ochiq (Q3). Tekshiriladigan kod natijasi — before_start_tx session.worker_role != aparatchi bo‘lsa None qaytaradi. V2 control ololmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Ochiq qaror Q3. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cancel).

Yaqin test — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`test · cancel sends only scoped session authority, without output data` · cancel_start_api_test.dart:89](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L89). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CANCEL-007

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Yangi apparat biriktirish ro‘yxatida yo‘q yoki bosma uchun so‘ralgan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Noto‘g‘ri yo‘l, WIP InUse qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cancel).

Aniq dalil — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226).

#### CR-CANCEL-008

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Ish yozuvi qo‘shilgan, marshrut yoki resurs guvohi o‘zgargan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Eski Start payloadi yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cancel).

Aniq dalil — [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304).

#### CR-CANCEL-009

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Faqat Rezka yorliq sozlamasi o‘zgargan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Ish yoki yo‘l o‘zgarishi bilan bir xil tekshirilmaydi. Sessiya olib tashlanadi. WIP Waiting, eski QR, miqdor, joy va lineage saqlanadi. Queue va rezerv oldingi holatda. Start va cancel_start auditi saqlanadi. O‘sha QR yana ishlatilishi mumkin. Oldingi kvitansiya yangi ishga ta’sir qilmaydi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** faol sessiya yo‘q, audit A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cancel).

Aniq dalil — [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96).

#### CR-CANCEL-010

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Ikkinchi shaxs shu ishni davom ettirib progress yozgan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshlovchi qaytgan bo‘lsa ham eski checkpoint endi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Start A1, keyingi ish A2 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. cancel-start. [Yo‘l va funksiyalar](#cancel).

Yaqin test — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CANCEL-011

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Ikkinchi shaxs shu ishni davom ettirib progress yozgan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshlovchi qaytgan bo‘lsa ham eski checkpoint endi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Start A1, keyingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/cancel-start`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. cancel-start. [Yo‘l va funksiyalar](#cancel).

Yaqin test — [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226) · [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` · cancel_start.rs:304](../../../tests/cancel_start.rs#L304). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## SCANHISTORY

### Kirim skani va skan tarixini ko‘rish

**Flutter va state** · [`_load` · scanned_wip.dart:116](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L116) · [`adminScannedWips` · mobile_api_scanned_wip.dart:70](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L70) · [`adminScannedWips` · mobile_api_scanned_wip.dart:87](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L87)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Router** · [`production_routes` · production.rs:14](../../../src/http/router/mobile/admin_route_parts/production.rs#L14)

**Ruxsat** · GET uchun operator, apparatus.queue.read va aniq apparat, order, stage. Yozuv uchun alohida manage.

**ERP, domen va saqlash** · [`production_map_scanned_wips` · scanned_wip.rs:17](../../../src/http/handlers/admin/production_maps/scanned_wip.rs#L17) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:187](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L187) · [`before_claim_tx` · scanned_wip.rs:66](../../../src/db/postgres_production_map/scanned_wip.rs#L66) · [`after_claim_tx` · scanned_wip.rs:107](../../../src/db/postgres_production_map/scanned_wip.rs#L107) · [`history_tx` · scanned_wip.rs:175](../../../src/db/postgres_production_map/scanned_wip.rs#L175) · [`project` · scanned_wip.rs:436](../../../src/db/postgres_production_map/scanned_wip.rs#L436) · [`production_map_scanned_wips` · scanned_wip.rs:12](../../../src/http/handlers/admin/production_maps/scanned_wip.rs#L12) · [`validate_scanned_wip_scope` · scanned_wip.rs:61](../../../src/core/production_map/scanned_wip.rs#L61) · [`project` · scanned_wip.rs:397](../../../src/db/postgres_production_map/scanned_wip.rs#L397) · [`build_started_progress` · build_started_progress.rs:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`SQL · 0184_scanned_wip_inputs` · 0184_scanned_wip_inputs.sql:3](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:367](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L367) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:368](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L368)

**Yaqin testlar** · [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111)

**Yozma asos** · [`scanned-wip-inputs` · scanned-wip-inputs.md:3](../../../docs/scanned-wip-inputs.md#L3)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SCANHISTORY-001](../operations/01-sessiya.md#cr-scanhistory-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-SCANHISTORY-002](../operations/01-sessiya.md#cr-scanhistory-002) | A1 → A2 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SCANHISTORY-003](../operations/01-sessiya.md#cr-scanhistory-003) | A1 → R1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SCANHISTORY-004](../operations/01-sessiya.md#cr-scanhistory-004) | R1 → A1 | ALLOWED | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-005](../operations/01-sessiya.md#cr-scanhistory-005) | R1 → R1 | ALLOWED | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-006](../operations/01-sessiya.md#cr-scanhistory-006) | R1 → R2 | ALLOWED | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-007](../operations/01-sessiya.md#cr-scanhistory-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-008](../operations/01-sessiya.md#cr-scanhistory-008) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-009](../operations/01-sessiya.md#cr-scanhistory-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-010](../operations/01-sessiya.md#cr-scanhistory-010) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-011](../operations/01-sessiya.md#cr-scanhistory-011) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SCANHISTORY-012](../operations/01-sessiya.md#cr-scanhistory-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SCANHISTORY-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Bir nechta kirim.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** PG oldingi holat va bog‘langan holatni kvitansiyada saqlaydi. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** claim A1 agar saqlangan bo‘lsa.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#scanhistory).

Aniq dalil — [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184).

#### CR-SCANHISTORY-002

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Shu buyurtma, apparat va bosqich.

**When** aparatchi#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Berilgan shartlarda ruxsat. Hamkasb ko‘rishi mumkin, lekin begona claim uchun token berilmaydi. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** claim A1 agar saqlangan bo‘lsa.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362).

#### CR-SCANHISTORY-003

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Shu buyurtma, apparat va bosqich.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Berilgan shartlarda ruxsat. Hamkasb ko‘rishi mumkin, lekin begona claim uchun token berilmaydi. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** claim A1 agar saqlangan bo‘lsa.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362).

#### CR-SCANHISTORY-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Master olgan yangi input.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Talab ALLOWED. Kodda CONDITIONAL. GET ochiq, ammo before_claim_tx None. Link saqlansa legacy satr chiqishi mumkin. Asl before_json yoki oldingi joyni tiklash kafolati yo‘q. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa claim R1 agar saqlangan bo‘lsa.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-005

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Master olgan yangi input.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Talab ALLOWED. Kodda CONDITIONAL. GET ochiq, ammo before_claim_tx None. Link saqlansa legacy satr chiqishi mumkin. Asl before_json yoki oldingi joyni tiklash kafolati yo‘q. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa claim R1 agar saqlangan bo‘lsa.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Master olgan yangi input.

**When** rezka_master#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Talab ALLOWED. Kodda CONDITIONAL. GET ochiq, ammo before_claim_tx None. Link saqlansa legacy satr chiqishi mumkin. Asl before_json yoki oldingi joyni tiklash kafolati yo‘q. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** shart bajarilsa claim R1 agar saqlangan bo‘lsa.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-007

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-008

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** aparatchi#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-010

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-011

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SCANHISTORY-012

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** rezka_master#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/scanned-wips`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#scanhistory).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`test · scanned WIP history loads only from header button on $station` · admin_production_map_scanned_wip_test_part.dart:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## RETURN

### Skan qilingan bitta WIPni qaytarish va rollback

**Flutter va state** · [`_returnWip` · scanned_wip.dart:146](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L146) · [`adminReturnScannedWip` · mobile_api_scanned_wip.dart:112](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L112) · [`adminReturnScannedWip` · mobile_api_scanned_wip.dart:142](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L142)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Router** · [`production_routes` · production.rs:15](../../../src/http/router/mobile/admin_route_parts/production.rs#L15)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`before_claim_tx` · scanned_wip.rs:66](../../../src/db/postgres_production_map/scanned_wip.rs#L66) · [`history_tx` · scanned_wip.rs:200](../../../src/db/postgres_production_map/scanned_wip.rs#L200) · [`project` · scanned_wip.rs:436](../../../src/db/postgres_production_map/scanned_wip.rs#L436) · [`execute` · operations.rs:67](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L67) · [`execute` · operations.rs:109](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L109) · [`remount_progress_input` · scanned_wip.rs:204](../../../src/core/production_map/scanned_wip.rs#L204) · [`production_map_return_scanned_wip` · scanned_wip.rs:41](../../../src/http/handlers/admin/production_maps/scanned_wip.rs#L41) · [`detach_scanned_input` · scanned_wip.rs:142](../../../src/core/production_map/scanned_wip.rs#L142) · [`source_evidence` · scanned_wip.rs:251](../../../src/db/postgres_production_map/scanned_wip.rs#L251) · [`consumption` · scanned_wip.rs:286](../../../src/db/postgres_production_map/scanned_wip.rs#L286) · [`execute` · operations.rs:20](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L20) · [`execute` · operations.rs:108](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L108) · [`SQL · 0184_scanned_wip_inputs` · 0184_scanned_wip_inputs.sql:3](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) · [`can_finish_scanned_session_tx` · cancel_start.rs:126](../../../src/db/postgres_production_map/cancel_start.rs#L126) · [`finish_scanned_session_tx` · cancel_start.rs:154](../../../src/db/postgres_production_map/cancel_start.rs#L154) · [`project` · scanned_wip.rs:458](../../../src/db/postgres_production_map/scanned_wip.rs#L458) · [`history_tx` · scanned_wip.rs:175](../../../src/db/postgres_production_map/scanned_wip.rs#L175) · [`before_start_tx` · checkpoint.rs:137](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L137) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:367](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L367) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:368](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L368)

**Yaqin testlar** · [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184) · [`scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes` · scanned_wip.rs:268](../../../tests/cancel_start/scanned_wip.rs#L268) · [`scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output` · scanned_wip.rs:316](../../../tests/cancel_start/scanned_wip.rs#L316)

**Yozma asos** · [`scanned-wip-inputs` · scanned-wip-inputs.md:16](../../../docs/scanned-wip-inputs.md#L16) · [`scanned-wip-inputs` · scanned-wip-inputs.md:23](../../../docs/scanned-wip-inputs.md#L23)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-RETURN-001](../operations/01-sessiya.md#cr-return-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RETURN-002](../operations/01-sessiya.md#cr-return-002) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RETURN-003](../operations/01-sessiya.md#cr-return-003) | A1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RETURN-004](../operations/01-sessiya.md#cr-return-004) | A1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RETURN-005](../operations/01-sessiya.md#cr-return-005) | A1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RETURN-006](../operations/01-sessiya.md#cr-return-006) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-007](../operations/01-sessiya.md#cr-return-007) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-008](../operations/01-sessiya.md#cr-return-008) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-009](../operations/01-sessiya.md#cr-return-009) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-010](../operations/01-sessiya.md#cr-return-010) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-011](../operations/01-sessiya.md#cr-return-011) | A1 → R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-012](../operations/01-sessiya.md#cr-return-012) | A1 → A2 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-013](../operations/01-sessiya.md#cr-return-013) | A1 → R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-014](../operations/01-sessiya.md#cr-return-014) | A1 → A2 → A3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RETURN-015](../operations/01-sessiya.md#cr-return-015) | A1 → R1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-RETURN-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi rulon Merge bilan processed, ammo sarflanmagan. Order yaroqli.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Avval birinchi, so‘ng oxirgi rulonni qaytarish. Avvalgi QR va miqdor bilan Waiting tiklanadi. Link olinadi, boshqa kirim tegilmaydi. Oxirgi bo‘lsa Start va yangi material da’vosi qaytadi. Audit va returned_at saqlanadi. Qoldiq input yoki tiklangan navbatdan davom etish. Bitta kvitansiyaga ikkinchi sarf yo‘q.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** qolgan claimlarga bog‘liq.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#return).

Aniq dalil — [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184).

#### CR-RETURN-002

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Oldingi kirimdan output bor. Keyin qo‘shilgan ikkinchi kirim hali unused.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Faqat yangi kirim qaytadi. Avvalgi chiqarish qoladi. Avvalgi QR va miqdor bilan Waiting tiklanadi. Link olinadi, boshqa kirim tegilmaydi. Oxirgi bo‘lsa Start va yangi material da’vosi qaytadi. Audit va returned_at saqlanadi. Qoldiq input yoki tiklangan navbatdan davom etish. Bitta kvitansiyaga ikkinchi sarf yo‘q.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** qolgan claimlarga bog‘liq.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#return).

Aniq dalil — [`scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output` · scanned_wip.rs:316](../../../tests/cancel_start/scanned_wip.rs#L316).

#### CR-RETURN-003

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Mavjud output qaysi Merge kirimidan sarflangani noma’lum.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Eski manba noaniq, token berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#return).

Aniq dalil — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54).

#### CR-RETURN-004

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Sarflangan input yoki output yozilishidan oldingi stale token.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Input, batch va sessiya o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#return).

Aniq dalil — [`scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes` · scanned_wip.rs:268](../../../tests/cancel_start/scanned_wip.rs#L268).

#### CR-RETURN-005

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. A2 hamkasbning tokenini yuboradi.

**When** aparatchi#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Claim va session boshqa ref. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#return).

Aniq dalil — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362).

#### CR-RETURN-006

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Actor ref boshqa.

**When** rezka_master#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Session yoki claim egasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-007

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Actor ref boshqa.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Session yoki claim egasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-008

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Actor ref boshqa.

**When** rezka_master#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Session yoki claim egasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-009

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Master yangi claimni o‘zi qaytarmoqchi. Legacy ishonchli checkpoint ham mavjud emas.

**When** rezka_master#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q3). Tekshiriladigan kod natijasi — Kvitansiya va Start checkpointi ikkalasi ham yaratilmaydi. Return uchun qayta tiklanadigan nusxa yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Ochiq qaror Q3. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-010

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. aparatchi#2 vaqtinchalik pauzadan Resume qildi, endi sessiya aparatchi#2 da.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-011

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. rezka_master#1 vaqtinchalik pauzadan Resume qildi, endi sessiya rezka_master#1 da.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-012

**aparatchi#1 → aparatchi#2 → aparatchi#2** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. aparatchi#2 vaqtinchalik pauzadan Resume qildi, endi sessiya aparatchi#2 da.

**When** aparatchi#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-013

**aparatchi#1 → rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. rezka_master#1 vaqtinchalik pauzadan Resume qildi, endi sessiya rezka_master#1 da.

**When** rezka_master#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362) · [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state` · temporary_pause.rs:520](../../../tests/temporary_pause.rs#L520). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-014

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. aparatchi#2 Merge qo‘shgan. aparatchi#3 hech bir claim egasi emas.

**When** aparatchi#3 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Begona xodimga ishlatilmagan rulon ham berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RETURN-015

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. rezka_master#1 Merge qo‘shgan. aparatchi#2 hech bir claim egasi emas.

**When** aparatchi#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Begona xodimga ishlatilmagan rulon ham berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. scanned-wip-inputs. [Yo‘l va funksiyalar](#return).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REOPEN

### Finishdan keyin Preview va Reopen

**Flutter va state** · [`_showWorkerWorkReactivation` · reactivation.dart:90](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation.dart#L90) · [`adminWorkReactivationPreview` · mobile_api_reactivation.dart:89](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation.dart#L89) · [`_showCompletedOrderReactivation` · reactivation.dart:47](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation.dart#L47) · [`adminReactivateCompletedWork` · mobile_api_reactivation.dart:138](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation.dart#L138)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Router** · [`production_routes` · production.rs:8](../../../src/http/router/mobile/admin_route_parts/production.rs#L8) · [`production_routes` · production.rs:9](../../../src/http/router/mobile/admin_route_parts/production.rs#L9)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`validate_reactivation_selector` · reactivation.rs:104](../../../src/core/production_map/reactivation.rs#L104) · [`prepare` · prepare.rs:114](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L114) · [`prepare` · prepare.rs:439](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L439) · [`execute` · preview.rs:181](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L181) · [`reverse_consumption` · preview.rs:340](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L340) · [`production_map_reactivation_preview` · reactivation.rs:5](../../../src/http/handlers/admin/production_maps/reactivation.rs#L5) · [`validate_reactivation_selector` · reactivation.rs:98](../../../src/core/production_map/reactivation.rs#L98) · [`production_map_reactivation` · reactivation.rs:27](../../../src/http/handlers/admin/production_maps/reactivation.rs#L27) · [`reactivate_completed_work` · reactivation.rs:152](../../../src/core/production_map/reactivation.rs#L152) · [`prepare` · prepare.rs:29](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L29) · [`prepare` · prepare.rs:57](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L57) · [`prepare` · prepare.rs:116](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L116) · [`execute` · preview.rs:49](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L49) · [`execute` · preview.rs:180](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L180) · [`execute` · preview.rs:309](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L309) · [`prepare` · prepare.rs:223](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L223) · [`prepare` · prepare.rs:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) · [`prepare` · prepare.rs:310](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L310) · [`prepare` · prepare.rs:377](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L377) · [`execute` · preview.rs:262](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L262) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323) · [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321) · [`reactivation_rejects_stale_unassigned_busy_and_final_closure` · work_reactivation.rs:531](../../../tests/work_reactivation.rs#L531) · [`test · reactivation retains exact preview identity and token: $batchId` · work_reactivation_api_test.dart:52](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L52) · [`test · reactivation denial cannot yield executable target: $reason` · work_reactivation_api_test.dart:94](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L94) · [`reactivation_preserves_history_reserves_wip_and_retries_once` · work_reactivation.rs:390](../../../tests/work_reactivation.rs#L390) · [`reactivation_compensates_material_consumption_without_duplicate_stock` · work_reactivation.rs:603](../../../tests/work_reactivation.rs#L603) · [`http_reactivation_retry_after_another_completion_acknowledges_original_receipt` · work_reactivation.rs:930](../../../tests/work_reactivation.rs#L930) · [`test · reactivation write failure is not replayed: $status` · work_reactivation_api_test.dart:157](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L157) · [`opening_wip_reactivation_validates_intake_status_and_exact_route` · work_reactivation.rs:768](../../../tests/work_reactivation.rs#L768) · [`cutting_continuation_records_frames_and_releases_previous_output_once` · work_reactivation.rs:853](../../../tests/work_reactivation.rs#L853) · [`lamination_downstream_claim_after_preview_does_not_invalidate_input_continuation` · continuation.rs:273](../../../tests/work_reactivation/continuation.rs#L273) · [`lamination_zero_leftover_completion_requires_a_new_input_without_restoring_consumed_roll` · continuation.rs:621](../../../tests/work_reactivation/continuation.rs#L621) · [`lamination_missing_remainder_evidence_reopens_inputless_without_reclaiming_old_stock` · continuation.rs:800](../../../tests/work_reactivation/continuation.rs#L800)

**Yozma asos** · [`premature-completion-reactivation` · premature-completion-reactivation.md:16](../../../docs/premature-completion-reactivation.md#L16) · [`premature-completion-reactivation` · premature-completion-reactivation.md:25](../../../docs/premature-completion-reactivation.md#L25)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REOPEN-001](../operations/01-sessiya.md#cr-reopen-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REOPEN-002](../operations/01-sessiya.md#cr-reopen-002) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REOPEN-003](../operations/01-sessiya.md#cr-reopen-003) | A1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REOPEN-004](../operations/01-sessiya.md#cr-reopen-004) | R1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REOPEN-005](../operations/01-sessiya.md#cr-reopen-005) | R1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REOPEN-006](../operations/01-sessiya.md#cr-reopen-006) | R1 → R2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REOPEN-007](../operations/01-sessiya.md#cr-reopen-007) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REOPEN-008](../operations/01-sessiya.md#cr-reopen-008) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REOPEN-009](../operations/01-sessiya.md#cr-reopen-009) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REOPEN-010](../operations/01-sessiya.md#cr-reopen-010) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REOPEN-011](../operations/01-sessiya.md#cr-reopen-011) | A1 → R1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-REOPEN-012](../operations/01-sessiya.md#cr-reopen-012) | A1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-REOPEN-013](../operations/01-sessiya.md#cr-reopen-013) | A1 → A2 → A1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REOPEN-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Mos final boundary, apparat bo‘sh, final closure yo‘q.

**When** aparatchi#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** Takroriy execute yangi sessiyani takrorlamaydi. Bog‘langan yangi paused sessiya aparatchi#1 nomidan. Tarixiy session, report va output aparatchi#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun A1 · **Keyin** eski yakun A1, yangi continuation A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reopen).

Aniq dalil — [`reactivation_preserves_history_reserves_wip_and_retries_once` · work_reactivation.rs:390](../../../tests/work_reactivation.rs#L390).

#### CR-REOPEN-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. A2 yangi smenada biriktirilgan.

**When** aparatchi#2 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** A1 tokenidan boshqacha token. A2 ning o‘z preview natijasi ishlaydi. Bog‘langan yangi paused sessiya aparatchi#2 nomidan. Tarixiy session, report va output aparatchi#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** A2 · **Avval** tarixiy yakun A1 · **Keyin** eski yakun A1, yangi continuation A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reopen).

Aniq dalil — [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321).

#### CR-REOPEN-003

**aparatchi#1 → rezka_master#1** · P0 · COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Master o‘z tokeni bilan ikki marta execute qiladi.

**When** rezka_master#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** Keyin o‘sha master Reclose qila oladi. Bog‘langan yangi paused sessiya rezka_master#1 nomidan. Tarixiy session, report va output aparatchi#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** R1 · **Avval** tarixiy yakun A1 · **Keyin** eski yakun A1, yangi continuation R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reopen).

Aniq dalil — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323).

#### CR-REOPEN-004

**rezka_master#1 → rezka_master#1** · P0 · COVERED

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Master o‘z tokeni bilan ikki marta execute qiladi.

**When** rezka_master#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** Keyin o‘sha master Reclose qila oladi. Bog‘langan yangi paused sessiya rezka_master#1 nomidan. Tarixiy session, report va output rezka_master#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** R1 · **Avval** tarixiy yakun R1 · **Keyin** eski yakun R1, yangi continuation R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reopen).

Aniq dalil — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323).

#### CR-REOPEN-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut, mos biriktirish.

**When** aparatchi#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** prepare manba rolini qabul qiladi. Token yangidan so‘ragan shaxsga bog‘langan. Bog‘langan yangi paused sessiya aparatchi#1 nomidan. Tarixiy session, report va output rezka_master#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun R1 · **Keyin** eski yakun R1, yangi continuation A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323) · [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REOPEN-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut, mos biriktirish.

**When** rezka_master#2 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** prepare manba rolini qabul qiladi. Token yangidan so‘ragan shaxsga bog‘langan. Bog‘langan yangi paused sessiya rezka_master#2 nomidan. Tarixiy session, report va output rezka_master#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** R2 · **Avval** tarixiy yakun R1 · **Keyin** eski yakun R1, yangi continuation R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323) · [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REOPEN-007

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** aparatchi#2 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** tarixiy yakun A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321).

#### CR-REOPEN-008

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** rezka_master#1 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** tarixiy yakun A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321).

#### CR-REOPEN-009

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** aparatchi#1 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321).

#### CR-REOPEN-010

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** rezka_master#2 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** tarixiy yakun R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` · continuation.rs:321](../../../tests/work_reactivation/continuation.rs#L321).

#### CR-REOPEN-011

**aparatchi#1 → rezka_master#1** · P0 · COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Master laminatsiya apparatidagi ishni tanlagan.

**When** rezka_master#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** R uchun faqat Cut. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** tarixiy yakun A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reopen).

Aniq dalil — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323).

#### CR-REOPEN-012

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Apparat band, eskirgan target yoki final closure.

**When** aparatchi#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** Execute paytida qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reopen).

Aniq dalil — [`reactivation_rejects_stale_unassigned_busy_and_final_closure` · work_reactivation.rs:531](../../../tests/work_reactivation.rs#L531).

#### CR-REOPEN-013

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Laminatsiya outputi allaqachon A2 tomonidan pastki bosqichga olingan.

**When** aparatchi#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** Berilgan shartlarda ruxsat. Mavjud downstream ish tortib olinmaydi. Faqat source input bo‘yicha davom. Bog‘langan yangi paused sessiya aparatchi#1 nomidan. Tarixiy session, report va output aparatchi#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun A1, downstream A2 · **Keyin** eski yakun A1, yangi continuation A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/preview` · `POST /v1/mobile/admin/production-maps/reactivation`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reopen).

Yaqin test — [`lamination_reactivation_preserves_downstream_work_and_reopens_only_input_paused` · continuation.rs:207](../../../tests/work_reactivation/continuation.rs#L207) · [`lamination_downstream_claim_after_preview_does_not_invalidate_input_continuation` · continuation.rs:273](../../../tests/work_reactivation/continuation.rs#L273). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## RECLOSE

### Ish boshlanmasdan Reclose

**Flutter va state** · [`_unstartedWorkerRecloseControl` · reactivation_reclose.dart:20](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation_reclose.dart#L20) · [`adminRecloseReactivatedWork` · mobile_api_reactivation_reclose.dart:52](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation_reclose.dart#L52) · [`_runWorkerReclose` · reactivation_reclose.dart:49](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation_reclose.dart#L49) · [`adminRecloseReactivatedWork` · mobile_api_reactivation_reclose.dart:66](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation_reclose.dart#L66)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Router** · [`production_routes` · production.rs:10](../../../src/http/router/mobile/admin_route_parts/production.rs#L10)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`execute` · reclose.rs:62](../../../src/db/postgres_production_map/reactivation/reclose.rs#L62) · [`queue_state_after_reclose` · reclose.rs:220](../../../src/db/postgres_production_map/reactivation/reclose.rs#L220) · [`settle_input` · reclose.rs:281](../../../src/db/postgres_production_map/reactivation/reclose.rs#L281) · [`production_map_reactivation_reclose` · reactivation.rs:153](../../../src/http/handlers/admin/production_maps/reactivation.rs#L153) · [`reclose_control` · reactivation.rs:26](../../../src/core/production_map/reactivation.rs#L26) · [`execute` · reclose.rs:40](../../../src/db/postgres_production_map/reactivation/reclose.rs#L40) · [`execute` · reclose.rs:94](../../../src/db/postgres_production_map/reactivation/reclose.rs#L94) · [`execute` · reclose.rs:194](../../../src/db/postgres_production_map/reactivation/reclose.rs#L194) · [`queue_state_after_reclose` · reclose.rs:268](../../../src/db/postgres_production_map/reactivation/reclose.rs#L268) · [`settle_raw` · reclose.rs:338](../../../src/db/postgres_production_map/reactivation/reclose.rs#L338) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216) · [`resume_and_reclose_from_independent_services_cannot_both_commit` · reclose.rs:415](../../../tests/work_reactivation/reclose.rs#L415) · [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323) · [`reclose_keeps_unfinished_stage_work_startable` · reclose.rs:5](../../../tests/work_reactivation/reclose.rs#L5) · [`reclose_preserves_report_only_astatka_but_rejects_legacy_new_output` · reclose.rs:76](../../../tests/work_reactivation/reclose.rs#L76) · [`test · reclose accepts the Rezka master who owns the continuation` · work_reactivation_reclose_api_test.dart:63](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart#L63) · [`test · lost reclose response is not replayed` · work_reactivation_reclose_api_test.dart:147](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart#L147)

**Yozma asos** · [`premature-completion-reactivation` · premature-completion-reactivation.md:26](../../../docs/premature-completion-reactivation.md#L26)

**Bog‘liq qadam** · [Finishdan keyin Preview va Reopen](../operations/01-sessiya.md#reopen)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-RECLOSE-001](../operations/01-sessiya.md#cr-reclose-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RECLOSE-002](../operations/01-sessiya.md#cr-reclose-002) | R1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RECLOSE-003](../operations/01-sessiya.md#cr-reclose-003) | A1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RECLOSE-004](../operations/01-sessiya.md#cr-reclose-004) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-005](../operations/01-sessiya.md#cr-reclose-005) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-006](../operations/01-sessiya.md#cr-reclose-006) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-007](../operations/01-sessiya.md#cr-reclose-007) | R1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RECLOSE-008](../operations/01-sessiya.md#cr-reclose-008) | A1 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RECLOSE-009](../operations/01-sessiya.md#cr-reclose-009) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-010](../operations/01-sessiya.md#cr-reclose-010) | A1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-011](../operations/01-sessiya.md#cr-reclose-011) | R1 → A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-012](../operations/01-sessiya.md#cr-reclose-012) | R1 → R2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-013](../operations/01-sessiya.md#cr-reclose-013) | A1 → A2 → A3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-014](../operations/01-sessiya.md#cr-reclose-014) | A1 → A2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-015](../operations/01-sessiya.md#cr-reclose-015) | A1 → R1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-016](../operations/01-sessiya.md#cr-reclose-016) | A1 → R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-017](../operations/01-sessiya.md#cr-reclose-017) | R1 → A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-018](../operations/01-sessiya.md#cr-reclose-018) | R1 → A1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-019](../operations/01-sessiya.md#cr-reclose-019) | R1 → R2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-020](../operations/01-sessiya.md#cr-reclose-020) | R1 → R2 → R3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RECLOSE-021](../operations/01-sessiya.md#cr-reclose-021) | A1 → A1 | CONDITIONAL | CONDITIONAL | CONDITIONAL | UNKNOWN | COVERED |
| [CR-RECLOSE-022](../operations/01-sessiya.md#cr-reclose-022) | A1 → R1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |

#### CR-RECLOSE-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. A1 yangi ishga kirishmagan.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Original son va report o‘zgarmaydi. Continuation yopiladi. Original yakun va miqdor saqlanadi, yangi batch hosil bo‘lmaydi. Qaytarilgan resurs holati qayta hisoblanadi. Tugallanmagan boshqa bosqichlar boshlanishi mumkin. Qayta Reopen uchun yangi preview.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** continuation yopiq, eski yakun saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115).

#### CR-RECLOSE-002

**rezka_master#1 → rezka_master#1** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. Cut, master davomni ochib, boshlamasdan yopadi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Xuddi shu kvitansiya takrorlansa ham aktiv continuation qolmaydi. Continuation yopiladi. Original yakun va miqdor saqlanadi, yangi batch hosil bo‘lmaydi. Qaytarilgan resurs holati qayta hisoblanadi. Tugallanmagan boshqa bosqichlar boshlanishi mumkin. Qayta Reopen uchun yangi preview.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** continuation yopiq, eski yakun saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323).

#### CR-RECLOSE-003

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. A2 shu apparatga ham biriktirilgan.

**When** aparatchi#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Reopen qilgan A1 dan boshqa shaxs. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216).

#### CR-RECLOSE-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. Xodim o‘zgargan.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Reclose role va ref bo‘yicha yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-005

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. Xodim o‘zgargan.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Reclose role va ref bo‘yicha yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. Xodim o‘zgargan.

**When** rezka_master#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Reclose role va ref bo‘yicha yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-007

**rezka_master#1 → aparatchi#1** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. Sun’iy sinovda A1.ref = R1.ref, rol boshqa.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Faqat satr tengligi yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323).

#### CR-RECLOSE-008

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. A1 bir marta Resume qilgan, so‘ng Re-pause orqali pauzaga qaytgan.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** _reactivation_started true. Reclose control tiklanmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216).

#### CR-RECLOSE-009

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. aparatchi#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-010

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. rezka_master#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-011

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. aparatchi#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-012

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. rezka_master#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R2, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-013

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. aparatchi#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#3 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-014

**aparatchi#1 → aparatchi#2 → rezka_master#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. aparatchi#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-015

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. rezka_master#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-016

**aparatchi#1 → rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. rezka_master#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-017

**rezka_master#1 → aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. aparatchi#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-018

**rezka_master#1 → aparatchi#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. aparatchi#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya A1, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-019

**rezka_master#1 → rezka_master#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. rezka_master#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R2, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-020

**rezka_master#1 → rezka_master#2 → rezka_master#3** · P0 · NOT_COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. rezka_master#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#3 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R3 · **Avval** sessiya R2, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. premature-completion-reactivation. [Yo‘l va funksiyalar](#reclose).

Yaqin test — [`unstarted_reclose_preserves_output_reports_and_can_repeat` · reclose.rs:115](../../../tests/work_reactivation/reclose.rs#L115) · [`reclose_rejects_owner_stage_and_work_started_even_after_repause` · reclose.rs:216](../../../tests/work_reactivation/reclose.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RECLOSE-021

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. Resume va Reclose bitta eski target bilan ikki parallel chaqiriqda.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Bitta commit. Yoki active sessiya qoladi, yoki continuation yopiladi. Ikkalasi birgalikda yozilmaydi. Tugallanmagan boshqa bosqichlar boshlanishi mumkin. Qayta Reopen uchun yangi preview.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa continuation yopiq, eski yakun saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`resume_and_reclose_from_independent_services_cannot_both_commit` · reclose.rs:415](../../../tests/work_reactivation/reclose.rs#L415).

#### CR-RECLOSE-022

**aparatchi#1 → rezka_master#1 → rezka_master#1** · P0 · COVERED

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. A1 yakunlagan, R1 o‘z preview’i bilan qayta ochgan, yangi ish yo‘q.

**When** rezka_master#1 dastlabki yakunni o‘zgartirmasdan Reclose qiladi.

**Then** Yangi sessiya egasi R1. Continuation yopiladi. Original yakun va miqdor saqlanadi, yangi batch hosil bo‘lmaydi. Qaytarilgan resurs holati qayta hisoblanadi. Tugallanmagan boshqa bosqichlar boshlanishi mumkin. Qayta Reopen uchun yangi preview.

**Amal ijrochisi** R1 · **Avval** continuation R1 · **Keyin** continuation yopiq, eski yakun saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#reclose).

Aniq dalil — [`rezka_master_can_reopen_and_reclose_eligible_cutting_work` · work_reactivation.rs:323](../../../tests/work_reactivation.rs#L323).


## PREFLIGHT

### Bosma rang sinovi va qayta ochish

**Flutter va state** · [`_runPrintPreflight` · read_only_sheet.dart:1626](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1626) · [`_confirmPrintPreflightReopen` · print_preflight_reopen.dart:120](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/print_preflight_reopen.dart#L120) · [`adminPrintPreflight` · mobile_api_admin_print_preflight.dart:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_print_preflight.dart#L103)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Router** · [`production_routes` · production.rs:182](../../../src/http/router/mobile/admin_route_parts/production.rs#L182)

**Ruxsat** · Admin workspace yoki assigned apparat. R yo‘lida print-preflight mavjud emas.

**ERP, domen va saqlash** · [`production_map_print_preflight` · print_preflight.rs:52](../../../src/http/handlers/admin/production_maps/print_preflight.rs#L52) · [`advance_print_preflight_at_revision` · print_preflight.rs:252](../../../src/core/production_map/print_preflight.rs#L252) · [`advance_print_preflight_at_revision` · print_preflight.rs:297](../../../src/core/production_map/print_preflight.rs#L297) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`production_map_print_preflight` · print_preflight.rs:50](../../../src/http/handlers/admin/production_maps/print_preflight.rs#L50) · [`is_live_at` · print_preflight.rs:71](../../../src/core/production_map/print_preflight.rs#L71) · [`begin_print_preflight` · print_preflight.rs:77](../../../src/core/production_map/print_preflight.rs#L77) · [`production_map_print_preflight` · print_preflight.rs:78](../../../src/http/handlers/admin/production_maps/print_preflight.rs#L78) · [`advance_print_preflight_at_revision` · print_preflight.rs:283](../../../src/core/production_map/print_preflight.rs#L283) · [`validate_print_preflight_start` · print_preflight.rs:314](../../../src/core/production_map/print_preflight.rs#L314) · [`put_with_event` · print_preflight.rs:80](../../../src/db/postgres_production_map/print_preflight.rs#L80) · [`consume_print_preflight_hold_tx` · print_preflight.rs:232](../../../src/db/postgres_production_map/print_preflight.rs#L232)

**Yaqin testlar** · [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107) · [`repeated_colour_transition_returns_committed_hold_without_invalidation` · print_preflight.rs:280](../../../src/core/production_map/tests/print_preflight.rs#L280) · [`another_orders_preflight_blocks_start_with_a_distinct_reason` · print_preflight.rs:313](../../../src/core/production_map/tests/print_preflight.rs#L313) · [`color_button_starts_preflight_and_locks_order_operations` · print_preflight.rs:386](../../../src/core/production_map/tests/print_preflight.rs#L386) · [`current_first_order_can_start_after_its_color_preflight_passes` · temporary_pause.rs:432](../../../tests/temporary_pause.rs#L432) · [`passed_colour_freeze_keeps_detail_controls_without_starting_production` · print_preflight.rs:138](../../../src/core/production_map/tests/print_preflight.rs#L138)

**Yozma asos** · [`snapshot-print-hold-reuse` · snapshot-print-hold-reuse.md:8](../../../docs/snapshot-print-hold-reuse.md#L8)

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PREFLIGHT-001](../operations/01-sessiya.md#cr-preflight-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PREFLIGHT-002](../operations/01-sessiya.md#cr-preflight-002) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-003](../operations/01-sessiya.md#cr-preflight-003) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-004](../operations/01-sessiya.md#cr-preflight-004) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-005](../operations/01-sessiya.md#cr-preflight-005) | G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-006](../operations/01-sessiya.md#cr-preflight-006) | D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-007](../operations/01-sessiya.md#cr-preflight-007) | G1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-008](../operations/01-sessiya.md#cr-preflight-008) | D1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-009](../operations/01-sessiya.md#cr-preflight-009) | G1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-010](../operations/01-sessiya.md#cr-preflight-010) | G1 → G2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-011](../operations/01-sessiya.md#cr-preflight-011) | D1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-012](../operations/01-sessiya.md#cr-preflight-012) | D1 → D2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-013](../operations/01-sessiya.md#cr-preflight-013) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-014](../operations/01-sessiya.md#cr-preflight-014) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PREFLIGHT-015](../operations/01-sessiya.md#cr-preflight-015) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-016](../operations/01-sessiya.md#cr-preflight-016) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREFLIGHT-017](../operations/01-sessiya.md#cr-preflight-017) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PREFLIGHT-001

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Rang sinovidan o‘tgan, Start hali bosilmagan.

**When** aparatchi#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Hold ID o‘zgarishsiz. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preflight).

Aniq dalil — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-PREFLIGHT-002

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** aparatchi#2 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-003

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-004

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-005

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** aparatchi#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-006

**admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** aparatchi#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-007

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-008

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-009

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-010

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#2 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-011

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-012

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#2 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q5. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-013

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. R sinovga aralashadi.

**When** rezka_master#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Rol yo‘li va bosma apparat mos kelmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-014

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Sinovdan keyin real ish boshlangan yoki eski revision qayta kelgan.

**When** aparatchi#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Tasdiq haqiqiy Startni orqaga qaytara olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preflight).

Aniq dalil — [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-PREFLIGHT-015

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P1 · NOT_COVERED

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. A2 Passed → Running → Passed siklini tugatgan.

**When** A1 dastlabki revision bilan reopen so‘raydi.

**Then** Revision bir sikl eskirgan, yangi qaror yozilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-016

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Bosma sinovini rahbar ochgan.

**When** rezka_master#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** R uchun Cut doirasi Bosma sinoviga o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREFLIGHT-017

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Bosma sinovini rahbar ochgan.

**When** rezka_master#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** R uchun Cut doirasi Bosma sinoviga o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/print-preflight`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preflight).

Yaqin test — [`reopen_passed_colour_restores_outcomes_without_moving_the_order` · print_preflight.rs:62](../../../src/core/production_map/tests/print_preflight.rs#L62) · [`reopen_colour_rejects_started_work_and_stale_persistence_requests` · print_preflight.rs:107](../../../src/core/production_map/tests/print_preflight.rs#L107). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## FINISH

### Complete va yakuniy hisobot

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:154](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L154)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_output_progress` · build_output_progress.rs:188](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L188) · [`next_queue_state` · state.rs:149](../../../src/core/production_map/queue/state.rs#L149) · [`plan_queue_action` · queue_action_plan.rs:99](../../../src/http/handlers/admin/production_maps/queue_action_plan.rs#L99) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`set_partial_station_completion` · queue_action_intent.rs:183](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L183) · [`build_output_progress` · build_output_progress.rs:143](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L143) · [`put_order_run_session_tx` · helpers.rs:82](../../../src/db/postgres_production_map/progress/helpers.rs#L82) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157) · [`check_completion_cycle` · rezka_wip_completion_waste.rs:424](../../../tests/rezka_wip_completion_waste.rs#L424) · [`laminatsiya_complete_keeps_state_successful_when_progress_print_fails` · laminatsiya.rs:889](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L889) · [`waiting_remainder_keeps_roll_completion_partial_until_last_input` · layer_remainder_wip.rs:211](../../../tests/layer_remainder_wip.rs#L211) · [`start_and_complete_flow` · tests.rs:208](../../../src/core/production_map/queue_state/tests.rs#L208)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

**Chegara** · A va R uchun doira umumiy bo‘lishi mumkin bo‘lgan uskuna — Cut. Bosma yoki laminatsiyaga R ishchi sifatida kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-FINISH-001](../operations/01-sessiya.md#cr-finish-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-FINISH-002](../operations/01-sessiya.md#cr-finish-002) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-FINISH-003](../operations/01-sessiya.md#cr-finish-003) | R1 → R1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-FINISH-004](../operations/01-sessiya.md#cr-finish-004) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-005](../operations/01-sessiya.md#cr-finish-005) | A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-006](../operations/01-sessiya.md#cr-finish-006) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-007](../operations/01-sessiya.md#cr-finish-007) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-008](../operations/01-sessiya.md#cr-finish-008) | A1 → A2 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-009](../operations/01-sessiya.md#cr-finish-009) | A1 → R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-010](../operations/01-sessiya.md#cr-finish-010) | R1 → A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-011](../operations/01-sessiya.md#cr-finish-011) | R1 → R2 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-012](../operations/01-sessiya.md#cr-finish-012) | A1 → A2 → A3 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-013](../operations/01-sessiya.md#cr-finish-013) | A1 → A2 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-014](../operations/01-sessiya.md#cr-finish-014) | A1 → R1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-015](../operations/01-sessiya.md#cr-finish-015) | A1 → R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-016](../operations/01-sessiya.md#cr-finish-016) | R1 → A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-017](../operations/01-sessiya.md#cr-finish-017) | R1 → A1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-018](../operations/01-sessiya.md#cr-finish-018) | R1 → R2 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-019](../operations/01-sessiya.md#cr-finish-019) | R1 → R2 → R3 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-020](../operations/01-sessiya.md#cr-finish-020) | A1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-021](../operations/01-sessiya.md#cr-finish-021) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-022](../operations/01-sessiya.md#cr-finish-022) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-023](../operations/01-sessiya.md#cr-finish-023) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-024](../operations/01-sessiya.md#cr-finish-024) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FINISH-025](../operations/01-sessiya.md#cr-finish-025) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-FINISH-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Bosma birinchi bosqich. Oldin o‘lchangan Pause, so‘ng Resume bo‘lgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Oldingi partiya va oxirgi partiya ikkisi ham saqlanadi. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#finish).

Aniq dalil — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-FINISH-002

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut yakuniy WIP.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Yakuniy waste report yo‘qolmaydi. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#finish).

Aniq dalil — [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). [Bajarildi · E02](../test-coverage/runs.md).

#### CR-FINISH-003

**rezka_master#1 → rezka_master#1** · P0 · COVERED

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. Faol sikl va kadrlar talabga mos.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Testda master Start va Complete qilib production_completed oladi. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#finish).

Aniq dalil — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-FINISH-004

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress aparatchi#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** yangi ijro A2, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`check_completion_cycle` · rezka_wip_completion_waste.rs:424](../../../tests/rezka_wip_completion_waste.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-005

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`check_completion_cycle` · rezka_wip_completion_waste.rs:424](../../../tests/rezka_wip_completion_waste.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-006

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`check_completion_cycle` · rezka_wip_completion_waste.rs:424](../../../tests/rezka_wip_completion_waste.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-007

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress rezka_master#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** yangi ijro R2, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`check_completion_cycle` · rezka_wip_completion_waste.rs:424](../../../tests/rezka_wip_completion_waste.rs#L424). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-008

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 oddiy Resume qilib olgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#2, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya A2, tarix A1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-009

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 oddiy Resume qilib olgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#1, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya R1, tarix A1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-010

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 oddiy Resume qilib olgan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#1, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya A1, tarix R1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-011

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 oddiy Resume qilib olgan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#2, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya R2, tarix R1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-012

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 oddiy Resume qilib olgan.

**When** aparatchi#3 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#2, yakunlashni aparatchi#3 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#3 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A3 · **Avval** sessiya A2, tarix A1 · **Keyin** yangi ijro A3, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-013

**aparatchi#1 → aparatchi#2 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 oddiy Resume qilib olgan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#2, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya A2, tarix A1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-014

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 oddiy Resume qilib olgan.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#1, yakunlashni aparatchi#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A2 · **Avval** sessiya R1, tarix A1 · **Keyin** yangi ijro A2, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-015

**aparatchi#1 → rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 oddiy Resume qilib olgan.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#1, yakunlashni rezka_master#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1, tarix A1 · **Keyin** yangi ijro R2, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-016

**rezka_master#1 → aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 oddiy Resume qilib olgan.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#1, yakunlashni aparatchi#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1, tarix R1 · **Keyin** yangi ijro A2, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-017

**rezka_master#1 → aparatchi#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 oddiy Resume qilib olgan.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#1, yakunlashni rezka_master#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R2 · **Avval** sessiya A1, tarix R1 · **Keyin** yangi ijro R2, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-018

**rezka_master#1 → rezka_master#2 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 oddiy Resume qilib olgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#2, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya R2, tarix R1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-019

**rezka_master#1 → rezka_master#2 → rezka_master#3** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 oddiy Resume qilib olgan.

**When** rezka_master#3 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#2, yakunlashni rezka_master#3 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#3 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R3 · **Avval** sessiya R2, tarix R1 · **Keyin** yangi ijro R3, eski output saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-020

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-021

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-022

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-023

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-024

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FINISH-025

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q38. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#finish).

Yaqin test — [`first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` · service_flow.rs:3095](../../../src/core/production_map/tests/service_flow.rs#L3095) · [`cooperative_parallel_finish_requires_each_local_report_and_waits_for_active_peer` · cooperative_flow.rs:157](../../../src/core/production_map/tests/cooperative_flow.rs#L157). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
