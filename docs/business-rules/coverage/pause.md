# Pauza va ijrochi almashuvi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-pause) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/pause.md) · [Kirish va SQL](../trace/pause.md) · [Sinovlar](../coverage/pause.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

BR-PAUSE-002, 005 va 006 uchun keyingi [test versiyalari va tekshiruv chegarasi](../README.md#qoshimcha-dalillar) ham amal qiladi.

## BR-PAUSE-001

[BR-PAUSE-001](../rules/pause.md#br-pause-001) Oddiy Pause · **VERIFIED** · qisman

- **Tayanch** [`tests/temporary_pause.rs:642`](../../../tests/temporary_pause.rs#L642) `repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output` — o‘tdi [E02](../test-runs.md#e02)
- [`src/core/production_map/tests/service_flow.rs:3097`](../../../src/core/production_map/tests/service_flow.rs#L3097) `first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:990`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L990) `laminatsiya_pause_does_not_persist_leftover_or_order_waste_metrics` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/basic.rs:4`](../../../src/http/admin_route_tests/queue_progress/basic.rs#L4) `queue_pause_prints_progress_qr_and_resume_uses_lookup` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:46`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L46) `legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not` — o‘tdi [E28](../test-runs.md#e28)

**Tayanch natijasi** Mazkur Bosma holatida bo‘sh oddiy Pause rad, natijali pauzadan keyin bitta batch qoladi. [`tekshiruv`:647](../../../tests/temporary_pause.rs#L647) · [`tekshiruv`:697](../../../tests/temporary_pause.rs#L697)

**Given** faol Rezkada qisman kadr saqlangan ikki bir xil boshlang‘ich nusxa bor

**When** birinchisida o‘lchovsiz oddiy Pause, ikkinchisida yaroqli temporary-pause tokeni yuboriladi

**Then** majburiy oddiy hisobot yetishmaganida rad. Temporary yangi batchsiz paused, saqlangan kadr va InUse input qoladi

## BR-PAUSE-002

[BR-PAUSE-002](../rules/pause.md#br-pause-002) Resume · **VERIFIED** · qisman · rollar qisman

- [`src/core/production_map/tests/service_flow.rs:4052`](../../../src/core/production_map/tests/service_flow.rs#L4052) `resume_without_resumable_wip_keeps_queue_paused` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/tests/service_flow.rs:3768`](../../../src/core/production_map/tests/service_flow.rs#L3768) `rezka_resume_preserves_output_frames_and_the_scanned_input_wip` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/resume_re_pause.rs:392`](../../../tests/resume_re_pause.rs#L392) `re_pause_belongs_to_the_worker_who_resumed_another_workers_session` — ishga tushirilmadi, ignore
- [`tests/template_plan_contract.rs:639`](../../../tests/template_plan_contract.rs#L639) `paused_rezka_http_resume_reuses_session_and_keeps_wip_ownership` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/template_plan_contract.rs:651`](../../../tests/template_plan_contract.rs#L651) `postgres_paused_rezka_http_resume_preserves_persistent_input` — o‘tkazib yuborildi [E09](../test-runs.md#e09)
- [`src/core/production_map/tests/service_flow.rs:3633`](../../../src/core/production_map/tests/service_flow.rs#L3633) `downstream_pause_resume_preserves_original_input_until_complete` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:2440`](../../../src/core/production_map/tests/service_flow.rs#L2440) `free_pick_laminatsiya_pause_switch_keeps_wip_and_blocks_only_running_work` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:2552`](../../../src/core/production_map/tests/service_flow.rs#L2552) `paused_next_order_resumes_after_previous_order_completed` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/resume_work_session.rs:232`](../../../src/core/production_map/tests/resume_work_session.rs#L232) `lamination_resume_keeps_its_input_while_rezka_uses_its_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/resume_work_session.rs:307`](../../../src/core/production_map/tests/resume_work_session.rs#L307) `lamination_resume_rejects_missing_unowned_or_finished_input` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/resume_work_session.rs:371`](../../../src/core/production_map/tests/resume_work_session.rs#L371) `opening_wip_resume_preserves_input_and_downstream_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/resume_work_session.rs:210`](../../../src/core/production_map/tests/resume_work_session.rs#L210) `print_resume_after_lamination_processed_its_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/resume_work_session.rs:200`](../../../src/core/production_map/tests/resume_work_session.rs#L200) `print_resume_preserves_waiting_outputs_across_multiple_cycles` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/resume_work_session.rs:205`](../../../src/core/production_map/tests/resume_work_session.rs#L205) `print_resume_while_lamination_is_using_its_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs:489`](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs#L489) `intermediate_rezka_all_individual_rolls_pause_and_resume_without_reusing_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/cross_role/resume.rs:185`](../../../src/core/production_map/tests/cross_role/resume.rs#L185) `cut_resume_re_pause_keeps_original_wip_and_credits_resumer` — o‘tdi [E33](../test-runs.md#e33)
- [`src/core/production_map/tests/cross_role/resume.rs:313`](../../../src/core/production_map/tests/cross_role/resume.rs#L313) `resume_rejects_unassigned_apparatus_and_completed_session` — o‘tdi [E33](../test-runs.md#e33)

**Tayanch natijasi** Rezka Resume yangi batch chiqarmaydi, kirim InUse, oldingi kadrlar o‘z holida qoladi. [`tekshiruv`:3883](../../../src/core/production_map/tests/service_flow.rs#L3883) · [`tekshiruv`:3885](../../../src/core/production_map/tests/service_flow.rs#L3885) · [`tekshiruv`:3900](../../../src/core/production_map/tests/service_flow.rs#L3900)

**Given** ikki masterga biriktirilgan Rezka, birinchidan qolgan RollDetached, bir xil WIP va oldingi history

**When** ikkinchi master boshqa qurilmada QR siz Resume qiladi, javob uziladi va xuddi shu buyruqni takrorlaydi

**Then** joriy ijrochi, yagona faol sessiya, eski output egasi va ikkinchi urinishdagi javob solishtiriladi. Yangi WIP yoki ikki marta sarf paydo bo‘lmasligi tekshiriladi.

## BR-PAUSE-003

[BR-PAUSE-003](../rules/pause.md#br-pause-003) Temporary Pause · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`tests/temporary_pause.rs:522`](../../../tests/temporary_pause.rs#L522) `temporary_pause_revalidates_worker_assignment_token_and_frozen_state` — o‘tdi [E02](../test-runs.md#e02)
- [`tests/temporary_pause.rs:704`](../../../tests/temporary_pause.rs#L704) `rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle` — o‘tdi [E02](../test-runs.md#e02)
- [`tests/temporary_pause_postgres.rs:641`](../../../tests/temporary_pause_postgres.rs#L641) `temporary_pause_http_checks_assignment_and_rejects_measurements` — ishga tushirilmadi, ignore
- [`test/temporary_pause_api_test.dart:122`](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L122) `temporary pause sends session authority without output or print data` — o‘tdi [V01](../test-runs.md#v01)
- [`src/core/production_map/tests/temporary_pause_latency.rs:107`](../../../src/core/production_map/tests/temporary_pause_latency.rs#L107) `temporary_pause_still_waits_for_broad_map_or_freeze_mutations` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/temporary_pause_latency.rs:51`](../../../src/core/production_map/tests/temporary_pause_latency.rs#L51) `temporary_pause_does_not_wait_for_another_apparatus` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/temporary_pause_latency.rs:74`](../../../src/core/production_map/tests/temporary_pause_latency.rs#L74) `temporary_pause_still_waits_for_its_own_apparatus` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Mos bo‘lmagan rolning urinishiga xato qaytadi, Frozen holatida vaqtincha pauza nazorati berilmaydi. [`tekshiruv`:530](../../../tests/temporary_pause.rs#L530) · [`tekshiruv`:637](../../../tests/temporary_pause.rs#L637) · [`tekshiruv`:638](../../../tests/temporary_pause.rs#L638)

**Given** bir Rezka tokeni aparatchi va masterda

**When** bir vaqtda temporary yuboriladi

**Then** bitta stop, yutgan actor eventda. Sessiya egasi avvalgi xodim, yangi output soni 0

## BR-PAUSE-004

[BR-PAUSE-004](../rules/pause.md#br-pause-004) Temporary Resume · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`tests/temporary_pause.rs:208`](../../../tests/temporary_pause.rs#L208) `urgent_order_output_does_not_close_or_restart_the_temporarily_removed_roll` — o‘tdi [E02](../test-runs.md#e02)
- [`tests/temporary_pause.rs:377`](../../../tests/temporary_pause.rs#L377) `moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move` — o‘tdi [E02](../test-runs.md#e02)
- [`tests/temporary_pause.rs:798`](../../../tests/temporary_pause.rs#L798) `temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint` — o‘tdi [E02](../test-runs.md#e02)
- [`tests/temporary_pause_postgres.rs:763`](../../../tests/temporary_pause_postgres.rs#L763) `temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume` — ishga tushirilmadi, ignore

**Tayanch natijasi** Shoshilinch ish oralig‘idan so‘ng eski sessiya va rulon boshlanish vaqti saqlanadi, yangi batch yo‘q. [`tekshiruv`:268](../../../tests/temporary_pause.rs#L268) · [`tekshiruv`:269](../../../tests/temporary_pause.rs#L269) · [`tekshiruv`:273](../../../tests/temporary_pause.rs#L273)

**Given** temporary paytida xomashyo rezervi yo‘qolgan

**When** boshqa assigned xodim Resume qiladi

**Then** eskirgan reservation sabab Resume rad. Yangi run, ikkinchi output yoki o‘zgargan input egasi yo‘q

## BR-PAUSE-005

[BR-PAUSE-005](../rules/pause.md#br-pause-005) Re-pause imkonini berish · **VERIFIED** · qisman · PG bajarilmagan

- **Tayanch** [`src/core/production_map/tests/cross_role/resume.rs:185`](../../../src/core/production_map/tests/cross_role/resume.rs#L185) `cut_resume_re_pause_keeps_original_wip_and_credits_resumer` — o‘tdi [E33](../test-runs.md#e33)
- [`tests/resume_re_pause.rs:392`](../../../tests/resume_re_pause.rs#L392) `re_pause_belongs_to_the_worker_who_resumed_another_workers_session` — ishga tushirilmadi, ignore
- [`tests/resume_re_pause.rs:456`](../../../tests/resume_re_pause.rs#L456) `rezka_master_can_re_pause_after_resuming_an_apparatchi_run` — ishga tushirilmadi, ignore
- [`test/resume_re_pause_api_test.dart:57`](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart#L57) `re-pause decodes the Rezka master and matches both role and ref` — o‘tdi [V01](../test-runs.md#v01)
- [`test/admin_production_map_re_pause_test_part.dart:287`](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L287) `re-pause hidden for absent or other worker checkpoint: $owner` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/production_map/tests/cross_role/resume.rs:230`](../../../src/core/production_map/tests/cross_role/resume.rs#L230) `stale_token_changed_inputs_and_revoked_scope_do_not_undo_work` — o‘tdi [E33](../test-runs.md#e33)
- [`src/core/production_map/tests/cross_role/resume.rs:348`](../../../src/core/production_map/tests/cross_role/resume.rs#L348) `checkpoint_is_bound_to_the_order_machine_session_and_active_state` — o‘tdi [E33](../test-runs.md#e33)
- [`src/core/production_map/tests/cross_role/resume.rs:387`](../../../src/core/production_map/tests/cross_role/resume.rs#L387) `explicit_handoff_freeze_temporary_and_new_claim_never_get_an_ordinary_token` — o‘tdi [E33](../test-runs.md#e33)
- [`test/admin_production_map_cross_role_test_part.dart:35`](../../../../accord_mobile_v2/test/admin_production_map_cross_role_test_part.dart#L35) `$id Cut hides a foreign checkpoint on an active order` — o‘tdi [V14](../test-runs.md#v14)
- [`test/cross_role/resume_test.dart:64`](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L64) `$id Cut uses the current authenticated operator and server token` — o‘tdi [V14](../test-runs.md#v14)
- [`tests/resume_re_pause/cross_role.rs:115`](../../../tests/resume_re_pause/cross_role.rs#L115) `cut_re_pause_restores_only_the_unused_resume_and_replays_its_receipt` — ishga tushirilmadi, ignore
- [`tests/resume_re_pause/cross_role.rs:317`](../../../tests/resume_re_pause/cross_role.rs#L317) `later_material_event_invalidates_every_cut_resume_without_rewriting_input` — ishga tushirilmadi, ignore

**Tayanch natijasi** Olti Rezka juftligida checkpointning worker_role va worker_ref maydonlari Resume qilgan shaxsga teng. Resume ID bo‘sh emas, voqea kalitiga mos. [`tekshiruv`:36](../../../src/core/production_map/tests/cross_role/resume.rs#L36) · [`tekshiruv`:37](../../../src/core/production_map/tests/cross_role/resume.rs#L37) · [`tekshiruv`:38](../../../src/core/production_map/tests/cross_role/resume.rs#L38) · [`tekshiruv`:46](../../../src/core/production_map/tests/cross_role/resume.rs#L46) [Saqlagich va PG chegarasi](../cross-role.md#juftliklar).

**Given** M1 dan A1 ga oddiy Rezka Resume saqlangan va PostgreSQL triggerlari faol

**When** boshqa tranzaksiyada material hodisasi commit bo‘ladi, A1 eski resume_id bilan murojaat qiladi

**Then** Nazorat nuqtasi eskirgan. Re-pause rad. Yangi material hodisasi va faol ish o‘zgarishsiz qolishi tekshiriladi.

## BR-PAUSE-006

[BR-PAUSE-006](../rules/pause.md#br-pause-006) Re-pause bajarish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/production_map/tests/cross_role/resume.rs:185`](../../../src/core/production_map/tests/cross_role/resume.rs#L185) `cut_resume_re_pause_keeps_original_wip_and_credits_resumer` — o‘tdi [E33](../test-runs.md#e33)
- [`tests/resume_re_pause.rs:328`](../../../tests/resume_re_pause.rs#L328) `re_pause_preserves_outputs_retries_and_repeated_resumes` — ishga tushirilmadi, ignore
- [`tests/resume_re_pause.rs:392`](../../../tests/resume_re_pause.rs#L392) `re_pause_belongs_to_the_worker_who_resumed_another_workers_session` — ishga tushirilmadi, ignore
- [`tests/resume_re_pause.rs:456`](../../../tests/resume_re_pause.rs#L456) `rezka_master_can_re_pause_after_resuming_an_apparatchi_run` — ishga tushirilmadi, ignore
- [`tests/resume_re_pause.rs:656`](../../../tests/resume_re_pause.rs#L656) `re_pause_and_output_race_commits_exactly_one_effect` — ishga tushirilmadi, ignore
- [`test/resume_re_pause_api_test.dart:82`](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart#L82) `re-pause command sends only identity and the expected resume` — o‘tdi [V01](../test-runs.md#v01)
- [`test/admin_production_map_re_pause_test_part.dart:159`](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L159) `Rezka master can re-pause from the order menu` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_re_pause_test_part.dart:173`](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L173) `re-pause then resume with immutable snapshot on $station, lost response=$loseResponse` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_re_pause_test_part.dart:297`](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L297) `re-pause rejected stale checkpoint refreshes without replay` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_re_pause_test_part.dart:314`](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L314) `re-pause completion is ignored after an account switch` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/production_map/tests/cross_role/resume.rs:199`](../../../src/core/production_map/tests/cross_role/resume.rs#L199) `only_the_employee_and_role_that_resumed_can_re_pause` — o‘tdi [E33](../test-runs.md#e33)
- [`src/core/production_map/tests/cross_role/resume.rs:230`](../../../src/core/production_map/tests/cross_role/resume.rs#L230) `stale_token_changed_inputs_and_revoked_scope_do_not_undo_work` — o‘tdi [E33](../test-runs.md#e33)
- [`src/core/production_map/tests/cross_role/resume.rs:348`](../../../src/core/production_map/tests/cross_role/resume.rs#L348) `checkpoint_is_bound_to_the_order_machine_session_and_active_state` — o‘tdi [E33](../test-runs.md#e33)
- [`src/core/production_map/tests/cross_role/resume.rs:457`](../../../src/core/production_map/tests/cross_role/resume.rs#L457) `cut_re_pause_route_refuses_management_without_touching_the_active_run` — o‘tdi [E33](../test-runs.md#e33)
- [`test/admin_production_map_cross_role_test_part.dart:59`](../../../../accord_mobile_v2/test/admin_production_map_cross_role_test_part.dart#L59) `$id Cut removes a rejected token without replaying the action` — o‘tdi [V14](../test-runs.md#v14)
- [`test/cross_role/resume_test.dart:64`](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L64) `$id Cut uses the current authenticated operator and server token` — o‘tdi [V14](../test-runs.md#v14)
- [`test/cross_role/resume_test.dart:104`](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L104) `$id switching identity during preparation cancels the write` — o‘tdi [V14](../test-runs.md#v14)
- [`test/cross_role/resume_test.dart:126`](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L126) `$id invalid or stale resume authority cannot create a second write` — o‘tdi [V14](../test-runs.md#v14)
- [`tests/resume_re_pause/cross_role.rs:115`](../../../tests/resume_re_pause/cross_role.rs#L115) `cut_re_pause_restores_only_the_unused_resume_and_replays_its_receipt` — ishga tushirilmadi, ignore
- [`tests/resume_re_pause/cross_role.rs:317`](../../../tests/resume_re_pause/cross_role.rs#L317) `later_material_event_invalidates_every_cut_resume_without_rewriting_input` — ishga tushirilmadi, ignore

**Tayanch natijasi** Rezka juftliklarida faol ish paused ga qaytdi, ijrochi Resume qilgan xodim bo‘lib qoldi. Oldingi WIP, QR va miqdor saqlandi, yangi Pause miqdori 0. Begona actor rad etilganda holat saqlandi. [`tekshiruv`:79](../../../src/core/production_map/tests/cross_role/resume.rs#L79) · [`tekshiruv`:99](../../../src/core/production_map/tests/cross_role/resume.rs#L99) · [`tekshiruv`:103](../../../src/core/production_map/tests/cross_role/resume.rs#L103) · [`tekshiruv`:110](../../../src/core/production_map/tests/cross_role/resume.rs#L110) · [`tekshiruv`:121](../../../src/core/production_map/tests/cross_role/resume.rs#L121) · [`tekshiruv`:143](../../../src/core/production_map/tests/cross_role/resume.rs#L143) [Saqlagich va PG chegarasi](../cross-role.md#juftliklar).

**Given** M1 dan M2 ga Rezka Resume, ID ikkalasida, PostgreSQL da bitta faol sessiya

**When** M1 va M2 bir ID bilan parallel Re-pause yuboradi va M2 javob yo‘qolgach yana takrorlaydi

**Then** M1 rad. M2 uchun faqat bir marta holat o‘zgaradi. Bitta receipt, bitta nol miqdorli hodisa, WIP ning asl egasi va yangi ijrochi alohida tekshiriladi.

## BR-PAUSE-007

[BR-PAUSE-007](../rules/pause.md#br-pause-007) Vaqtinchalik pauza javobini qabul qilish · **VERIFIED** · qisman · E2E yo‘q

- **Tayanch** [`test/temporary_pause_api_test.dart:159`](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L159) `temporary pause lost response never retries the write` — o‘tdi [V01](../test-runs.md#v01)
- [`test/temporary_pause_api_test.dart:192`](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L192) `temporary pause ignores completion after scope changes, server=$switchServer` — o‘tdi [V01](../test-runs.md#v01)
- [`test/temporary_pause_api_test.dart:170`](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L170) `temporary pause rejects training and demo locally` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Javob yo‘qolganda V2 xato oladi va yozish so‘rovini bir martagina yuboradi. [`tekshiruv`:162](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L162) · [`tekshiruv`:167](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L167)

**Given** PG commit bo‘ldi, javob uzildi

**When** V2 yangi snapshot oladi

**Then** ikkinchi POST yo‘q, marker bir marta ko‘rinadi

## BR-PAUSE-008

[BR-PAUSE-008](../rules/pause.md#br-pause-008) Rulonni yechish va smena · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/tests/service_flow.rs:3211`](../../../src/core/production_map/tests/service_flow.rs#L3211) `laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1356`](../../../src/core/production_map/tests/order_control.rs#L1356) `roll_detached_order_can_freeze_unfreeze_and_refreeze` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/queue_state/tests.rs:224`](../../../src/core/production_map/queue_state/tests.rs#L224) `progress_actions_pause_resume_and_complete_active_order` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/tests/service_flow.rs:3216`](../../../src/core/production_map/tests/service_flow.rs#L3216) `cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:227`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L227) `repeated_lamination_target_keeps_exact_pin_through_handoff_remove_and_resume` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs:676`](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs#L676) `intermediate_rezka_all_cards_issue_detaches_and_resumes_without_qr` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs:672`](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs#L672) `intermediate_rezka_last_card_issue_detaches_and_resumes` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:46`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L46) `legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not` — o‘tdi [E28](../test-runs.md#e28)

**Tayanch natijasi** Smena topshirilganda kirim InUse. Yechilgach navbat paused va kirim Waiting. [`tekshiruv`:3310](../../../src/core/production_map/tests/service_flow.rs#L3310) · [`tekshiruv`:3336](../../../src/core/production_map/tests/service_flow.rs#L3336) · [`tekshiruv`:3343](../../../src/core/production_map/tests/service_flow.rs#L3343)

**Given** bosma roll_detached va worker_handoff false

**When** boshqa biriktirilgan operator oddiy Resume so‘ng re-pause qiladi

**Then** mos checkpoint bo‘lsa roll_detached tiklanadi
