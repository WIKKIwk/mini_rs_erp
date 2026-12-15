# Testlar · 16

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-15.md)

## TST-0406

[`tests/work_reactivation/reclose.rs`](../../../tests/work_reactivation/reclose.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`reclose_keeps_unfinished_stage_work_startable`:5](../../../tests/work_reactivation/reclose.rs#L5) | ignore, ishlatilmadi | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`reclose_preserves_report_only_astatka_but_rejects_legacy_new_output`:76](../../../tests/work_reactivation/reclose.rs#L76) | ignore, ishlatilmadi | [BR-CLOSE-004](../rules/close.md#br-close-004) |

## TST-0407

[`tests/worker_queue_window.rs`](../../../tests/worker_queue_window.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`all_window_keeps_the_workers_complete_history`:500](../../../tests/worker_queue_window.rs#L500) | o‘tdi [E14](../test-runs.md#e14) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |

## TST-0408

[`tests/worker_queue_window/worker_list.rs`](../../../tests/worker_queue_window/worker_list.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`page_stream::worker_list::worker_list_http_matches_existing_windows_ranks_and_cursors_without_domain_records`:131](../../../tests/worker_queue_window/worker_list.rs#L131) | o‘tdi [E14](../test-runs.md#e14) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |
| [`page_stream::worker_list::worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order`:259](../../../tests/worker_queue_window/worker_list.rs#L259) | yiqildi [E15](../test-runs.md#e15) | [BR-SYNC-002](../rules/sync.md#br-sync-002) |
| [`page_stream::worker_list::worker_detail_history_fallback_requires_persisted_assigned_apparatus_history`:315](../../../tests/worker_queue_window/worker_list.rs#L315) | o‘tdi [E14](../test-runs.md#e14) | [BR-SYNC-002](../rules/sync.md#br-sync-002) |
| [`page_stream::worker_list::worker_list_pins_active_order_and_preserves_free_pick_search_semantics`:374](../../../tests/worker_queue_window/worker_list.rs#L374) | o‘tdi [E14](../test-runs.md#e14) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |

## TST-0409

[`src/core/production_map/tests/cross_role/resume.rs`](../../../src/core/production_map/tests/cross_role/resume.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::cross_role::resume::cut_resume_re_pause_keeps_original_wip_and_credits_resumer`:185](../../../src/core/production_map/tests/cross_role/resume.rs#L185) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`core::production_map::tests::service_flow::cross_role::resume::only_the_employee_and_role_that_resumed_can_re_pause`:199](../../../src/core/production_map/tests/cross_role/resume.rs#L199) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`core::production_map::tests::service_flow::cross_role::resume::stale_token_changed_inputs_and_revoked_scope_do_not_undo_work`:230](../../../src/core/production_map/tests/cross_role/resume.rs#L230) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`core::production_map::tests::service_flow::cross_role::resume::resume_rejects_unassigned_apparatus_and_completed_session`:313](../../../src/core/production_map/tests/cross_role/resume.rs#L313) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::cross_role::resume::checkpoint_is_bound_to_the_order_machine_session_and_active_state`:348](../../../src/core/production_map/tests/cross_role/resume.rs#L348) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`core::production_map::tests::service_flow::cross_role::resume::explicit_handoff_freeze_temporary_and_new_claim_never_get_an_ordinary_token`:387](../../../src/core/production_map/tests/cross_role/resume.rs#L387) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) |
| [`core::production_map::tests::service_flow::cross_role::resume::cut_re_pause_route_refuses_management_without_touching_the_active_run`:457](../../../src/core/production_map/tests/cross_role/resume.rs#L457) | o‘tdi [E33](../test-runs.md#e33) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |

## TST-0410

[`src/http/handlers/admin/production_maps/dimension_tests.rs`](../../../src/http/handlers/admin/production_maps/dimension_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::raw_material_details::dimension_tests::structured_stock_width_wins_over_legacy_item_text`:4](../../../src/http/handlers/admin/production_maps/dimension_tests.rs#L4) | o‘tdi [E31](../test-runs.md#e31) | [BR-MATERIAL-003](../rules/material.md#br-material-003) |
| [`http::handlers::admin::production_maps::raw_material_details::dimension_tests::legacy_stock_still_reads_width_from_text`:22](../../../src/http/handlers/admin/production_maps/dimension_tests.rs#L22) | o‘tdi [E31](../test-runs.md#e31) | [BR-MATERIAL-003](../rules/material.md#br-material-003) |
| [`http::handlers::admin::production_maps::raw_material_details::dimension_tests::tayyorlov_masteri_bypasses_only_the_rulon_width_restriction`:32](../../../src/http/handlers/admin/production_maps/dimension_tests.rs#L32) | o‘tdi [E31](../test-runs.md#e31) | [BR-MATERIAL-003](../rules/material.md#br-material-003) |

## TST-0411

[`src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs`](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::raw_materials::raw_material_assignment_quantity_tests::preparation_roll_is_attached_but_only_cut_children_are_executable`:4](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L4) | o‘tdi [E31](../test-runs.md#e31) | [BR-MATERIAL-003](../rules/material.md#br-material-003) |
| [`http::handlers::admin::production_maps::raw_materials::raw_material_assignment_quantity_tests::quantity_ledger_preserves_received_consumed_remaining_invariant`:44](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L44) | o‘tdi [E31](../test-runs.md#e31) | [BR-MATERIAL-010](../rules/material.md#br-material-010) |
| [`http::handlers::admin::production_maps::raw_materials::raw_material_assignment_quantity_tests::staged_placement_matches_canonical_id_not_display_name`:65](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L65) | o‘tdi [E31](../test-runs.md#e31) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |

## TST-0412

[`test/admin_production_map_cross_role_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_cross_role_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`$id Cut hides a foreign checkpoint on an active order`:35](../../../../accord_mobile_v2/test/admin_production_map_cross_role_test_part.dart#L35) | o‘tdi [V14](../test-runs.md#v14) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) |
| [`$id Cut removes a rejected token without replaying the action`:59](../../../../accord_mobile_v2/test/admin_production_map_cross_role_test_part.dart#L59) | o‘tdi [V14](../test-runs.md#v14) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |

## TST-0413

[`test/cross_role/resume_test.dart`](../../../../accord_mobile_v2/test/cross_role/resume_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`$id Cut uses the current authenticated operator and server token`:64](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L64) | o‘tdi [V14](../test-runs.md#v14) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`$id switching identity during preparation cancels the write`:104](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L104) | o‘tdi [V14](../test-runs.md#v14) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`$id invalid or stale resume authority cannot create a second write`:126](../../../../accord_mobile_v2/test/cross_role/resume_test.dart#L126) | o‘tdi [V14](../test-runs.md#v14) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |

## TST-0414

[`tests/resume_re_pause/cross_role.rs`](../../../tests/resume_re_pause/cross_role.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`cut_re_pause_restores_only_the_unused_resume_and_replays_its_receipt`:115](../../../tests/resume_re_pause/cross_role.rs#L115) | ignore, ishlatilmadi | [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`later_material_event_invalidates_every_cut_resume_without_rewriting_input`:317](../../../tests/resume_re_pause/cross_role.rs#L317) | ignore, ishlatilmadi | [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
