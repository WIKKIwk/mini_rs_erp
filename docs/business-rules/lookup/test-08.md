# Testlar · 08

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-07.md) · [Keyingi](test-09.md)

## TST-0190

[`src/http/admin_route_tests/supply_tasks.rs`](../../../src/http/admin_route_tests/supply_tasks.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::supply_tasks::supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search`:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-007](../rules/sync.md#br-sync-007) |
| [`http::admin_route_tests::supply_tasks::supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks`:225](../../../src/http/admin_route_tests/supply_tasks.rs#L225) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-007](../rules/sync.md#br-sync-007) |
| [`http::admin_route_tests::supply_tasks::supply_tasks_qolip_readiness_is_warehouse_scoped_and_failures_are_not_ready`:290](../../../src/http/admin_route_tests/supply_tasks.rs#L290) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-007](../rules/sync.md#br-sync-007) |
| [`http::admin_route_tests::supply_tasks::supply_tasks_stale_selection_falls_back_and_qolip_picker_excludes_other_machines`:323](../../../src/http/admin_route_tests/supply_tasks.rs#L323) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-007](../rules/sync.md#br-sync-007) |
| [`supply_tasks_live_sends_readiness_delta_without_queue_or_global_payload_changes`:463](../../../src/http/admin_route_tests/supply_tasks.rs#L463) | bajarilishi tasdiqlanmadi | [BR-SYNC-007](../rules/sync.md#br-sync-007) |

## TST-0191

[`src/http/admin_route_tests/warehouses_groups.rs`](../../../src/http/admin_route_tests/warehouses_groups.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::warehouses_groups::warehouse_items_are_filtered_searched_and_paginated_on_the_backend`:45](../../../src/http/admin_route_tests/warehouses_groups.rs#L45) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-009](../rules/stock.md#br-stock-009) |
| [`http::admin_route_tests::warehouses_groups::legacy_apparatus_upsert_payload_is_rejected`:147](../../../src/http/admin_route_tests/warehouses_groups.rs#L147) | o‘tdi [E16](../test-runs.md#e16) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) |
| [`http::admin_route_tests::warehouses_groups::admin_can_create_list_and_rename_canonical_apparatus`:266](../../../src/http/admin_route_tests/warehouses_groups.rs#L266) | o‘tdi [E16](../test-runs.md#e16) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) |
| [`http::admin_route_tests::warehouses_groups::apparatus_compatibility_scope_survives_display_name_rename`:421](../../../src/http/admin_route_tests/warehouses_groups.rs#L421) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-011](../rules/stock.md#br-stock-011) |
| [`http::admin_route_tests::warehouses_groups::legacy_true_warehouse_scope_remains_name_keyed`:500](../../../src/http/admin_route_tests/warehouses_groups.rs#L500) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-011](../rules/stock.md#br-stock-011) |
| [`http::admin_route_tests::warehouses_groups::apparatus_queue_reader_can_list_but_cannot_create_apparatus`:528](../../../src/http/admin_route_tests/warehouses_groups.rs#L528) | o‘tdi [E16](../test-runs.md#e16) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) |
| [`http::admin_route_tests::warehouses_groups::admin_can_create_general_warehouse_and_list_it_for_gscale`:573](../../../src/http/admin_route_tests/warehouses_groups.rs#L573) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-010](../rules/stock.md#br-stock-010) |
| [`http::admin_route_tests::warehouses_groups::apparatus_assignment_rejects_syntactically_valid_nonexistent_id`:629](../../../src/http/admin_route_tests/warehouses_groups.rs#L629) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-011](../rules/stock.md#br-stock-011) |
| [`http::admin_route_tests::warehouses_groups::warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers`:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-011](../rules/stock.md#br-stock-011) |
| [`http::admin_route_tests::warehouses_groups::admin_can_remove_one_warehouse_assignment`:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-011](../rules/stock.md#br-stock-011) |
| [`http::admin_route_tests::warehouses_groups::admin_deletes_empty_warehouse_and_its_assignments`:794](../../../src/http/admin_route_tests/warehouses_groups.rs#L794) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-010](../rules/stock.md#br-stock-010) |
| [`http::admin_route_tests::warehouses_groups::warehouse_products_require_confirmation_and_active_reservations_block_delete`:845](../../../src/http/admin_route_tests/warehouses_groups.rs#L845) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-010](../rules/stock.md#br-stock-010) |
| [`http::admin_route_tests::warehouses_groups::material_taminotchi_warehouses_are_limited_to_assigned_warehouses`:905](../../../src/http/admin_route_tests/warehouses_groups.rs#L905) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-009](../rules/stock.md#br-stock-009) |
| [`http::admin_route_tests::warehouses_groups::werka_without_assignment_gets_an_empty_warehouse_catalog`:1010](../../../src/http/admin_route_tests/warehouses_groups.rs#L1010) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-009](../rules/stock.md#br-stock-009) |
| [`http::admin_route_tests::warehouses_groups::material_taminotchi_warehouse_summary_uses_assigned_warehouses_only`:1032](../../../src/http/admin_route_tests/warehouses_groups.rs#L1032) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-009](../rules/stock.md#br-stock-009) |
| [`http::admin_route_tests::warehouses_groups::werka_warehouse_summary_and_items_use_assigned_warehouse_scope`:1067](../../../src/http/admin_route_tests/warehouses_groups.rs#L1067) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-009](../rules/stock.md#br-stock-009) |
| [`http::admin_route_tests::warehouses_groups::material_taminotchi_sees_only_own_warehouse_assignments`:1219](../../../src/http/admin_route_tests/warehouses_groups.rs#L1219) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-011](../rules/stock.md#br-stock-011) |

## TST-0192

[`src/http/admin_route_tests/werka_paddon_receipt.rs`](../../../src/http/admin_route_tests/werka_paddon_receipt.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::werka_paddon_receipt::werka_paddon_receipt_requires_auth_and_exact_role`:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) |
| [`http::admin_route_tests::werka_paddon_receipt::werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup`:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) |

## TST-0193

[`src/http/admin_route_tests/workers.rs`](../../../src/http/admin_route_tests/workers.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::workers::admin_workers_are_separate_from_users_and_persist_level`:12](../../../src/http/admin_route_tests/workers.rs#L12) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-010](../rules/access.md#br-access-010) |
| [`http::admin_route_tests::workers::admin_worker_phone_update_accepts_nine_digit_local_phone`:79](../../../src/http/admin_route_tests/workers.rs#L79) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-010](../rules/access.md#br-access-010) |
| [`http::admin_route_tests::workers::admin_worker_phone_update_returns_duplicate_phone_error`:113](../../../src/http/admin_route_tests/workers.rs#L113) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-010](../rules/access.md#br-access-010) |
| [`http::admin_route_tests::workers::admin_worker_delete_requires_connection_confirmation_and_cleans_assignments`:161](../../../src/http/admin_route_tests/workers.rs#L161) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-011](../rules/access.md#br-access-011) |
| [`http::admin_route_tests::workers::admin_worker_delete_is_blocked_by_active_work_even_when_confirmed`:269](../../../src/http/admin_route_tests/workers.rs#L269) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-011](../rules/access.md#br-access-011) |
| [`http::admin_route_tests::workers::admin_worker_delete_is_blocked_by_open_qolip_checkout`:334](../../../src/http/admin_route_tests/workers.rs#L334) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-011](../rules/access.md#br-access-011) |
| [`http::admin_route_tests::workers::admin_worker_groups_save_custom_codes_schedule_and_reject_duplicate_worker`:420](../../../src/http/admin_route_tests/workers.rs#L420) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-006](../rules/machine.md#br-machine-006) |
| [`http::admin_route_tests::workers::admin_worker_group_can_be_renamed_without_leaving_the_old_group`:632](../../../src/http/admin_route_tests/workers.rs#L632) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-006](../rules/machine.md#br-machine-006) |
| [`http::admin_route_tests::workers::admin_worker_profile_detail_returns_assignments_and_activity`:820](../../../src/http/admin_route_tests/workers.rs#L820) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-010](../rules/access.md#br-access-010) |
| [`http::admin_route_tests::workers::replacement_worker_with_same_name_does_not_inherit_old_history`:944](../../../src/http/admin_route_tests/workers.rs#L944) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-010](../rules/access.md#br-access-010) · [BR-ACCESS-011](../rules/access.md#br-access-011) |

## TST-0194

[`src/http/calculate_route_tests.rs`](../../../src/http/calculate_route_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::calculate_route_tests::calculate_material_upsert_creates_catalog_item_in_rulon_group`:70](../../../src/http/calculate_route_tests.rs#L70) | o‘tdi [E18](../test-runs.md#e18) | [BR-CALC-006](../rules/calc.md#br-calc-006) |
| [`http::calculate_route_tests::calculate_material_upsert_reuses_catalog_item_with_matching_name`:132](../../../src/http/calculate_route_tests.rs#L132) | o‘tdi [E18](../test-runs.md#e18) | [BR-CALC-006](../rules/calc.md#br-calc-006) |
| [`http::calculate_route_tests::calculate_orders_round_trip_on_server_without_kg`:201](../../../src/http/calculate_route_tests.rs#L201) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-PLAN-003](../rules/plan.md#br-plan-003) |
| [`http::calculate_route_tests::calculate_order_image_upload_and_view_are_owner_scoped`:287](../../../src/http/calculate_route_tests.rs#L287) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-004](../rules/plan.md#br-plan-004) |
| [`http::calculate_route_tests::calculate_order_image_upload_rejects_non_image_bytes`:367](../../../src/http/calculate_route_tests.rs#L367) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-004](../rules/plan.md#br-plan-004) |
| [`http::calculate_route_tests::calculate_orders_reject_supplier`:398](../../../src/http/calculate_route_tests.rs#L398) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-001](../rules/plan.md#br-plan-001) |

## TST-0195

[`src/http/gscale_route_tests/material_receipt.rs`](../../../src/http/gscale_route_tests/material_receipt.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::gscale_route_tests::material_receipt::material_receipt_print_uses_parallel_driver_first_flow`:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-007](../rules/batch.md#br-batch-007) |
| [`http::gscale_route_tests::material_receipt::material_taminotchi_can_print_material_receipt`:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-007](../rules/batch.md#br-batch-007) |
| [`http::gscale_route_tests::material_receipt::material_taminotchi_gscale_items_are_limited_to_assigned_item_groups`:220](../../../src/http/gscale_route_tests/material_receipt.rs#L220) | o‘tdi [E06](../test-runs.md#e06) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) |
| [`http::gscale_route_tests::material_receipt::material_taminotchi_gscale_items_include_child_groups_from_assigned_parent`:270](../../../src/http/gscale_route_tests/material_receipt.rs#L270) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-001](../rules/batch.md#br-batch-001) |
| [`http::gscale_route_tests::material_receipt::material_taminotchi_direct_receipt_requires_catalog_dimensions`:320](../../../src/http/gscale_route_tests/material_receipt.rs#L320) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-007](../rules/batch.md#br-batch-007) |

## TST-0196

[`src/http/gscale_route_tests/order_materials.rs`](../../../src/http/gscale_route_tests/order_materials.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::gscale_route_tests::order_materials::material_tasks_reads_window_once_with_user_group_scope`:203](../../../src/http/gscale_route_tests/order_materials.rs#L203) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-001](../rules/batch.md#br-batch-001) |
| [`http::gscale_route_tests::order_materials::material_tasks_rejects_other_roles`:222](../../../src/http/gscale_route_tests/order_materials.rs#L222) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-001](../rules/batch.md#br-batch-001) |

## TST-0197

[`src/http/gscale_route_tests/rps_batch.rs`](../../../src/http/gscale_route_tests/rps_batch.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::gscale_route_tests::rps_batch::tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination`:18](../../../src/http/gscale_route_tests/rps_batch.rs#L18) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |
| [`http::gscale_route_tests::rps_batch::rps_batch_start_state_stop_is_persisted_by_rs`:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-006](../rules/batch.md#br-batch-006) |
| [`http::gscale_route_tests::rps_batch::material_taminotchi_updates_active_batch_context_in_place`:156](../../../src/http/gscale_route_tests/rps_batch.rs#L156) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-003](../rules/batch.md#br-batch-003) |
| [`http::gscale_route_tests::rps_batch::rps_batch_rejects_stale_print_context_before_any_side_effect`:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-004](../rules/batch.md#br-batch-004) |
| [`http::gscale_route_tests::rps_batch::rps_batch_duplicate_count_records_distinct_products_and_epcs`:476](../../../src/http/gscale_route_tests/rps_batch.rs#L476) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-004](../rules/batch.md#br-batch-004) |
| [`http::gscale_route_tests::rps_batch::rps_batch_client_print_prepares_then_confirms_without_driver`:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-005](../rules/batch.md#br-batch-005) |
| [`http::gscale_route_tests::rps_batch::rps_batch_start_rejects_overwriting_active_cycle`:669](../../../src/http/gscale_route_tests/rps_batch.rs#L669) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |
| [`http::gscale_route_tests::rps_batch::rps_batch_print_waits_for_receipt_submit_before_success`:700](../../../src/http/gscale_route_tests/rps_batch.rs#L700) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-004](../rules/batch.md#br-batch-004) |
| [`http::gscale_route_tests::rps_batch::rps_batch_stop_waits_for_in_flight_print_and_then_closes_exact_batch`:766](../../../src/http/gscale_route_tests/rps_batch.rs#L766) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-006](../rules/batch.md#br-batch-006) |
| [`http::gscale_route_tests::rps_batch::rps_batch_print_failure_is_returned_and_stops_the_batch`:842](../../../src/http/gscale_route_tests/rps_batch.rs#L842) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-004](../rules/batch.md#br-batch-004) |
| [`http::gscale_route_tests::rps_batch::rps_batch_start_requires_positive_material_length`:1032](../../../src/http/gscale_route_tests/rps_batch.rs#L1032) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |
| [`http::gscale_route_tests::rps_batch::material_taminotchi_rps_batch_start_requires_roll_dimensions`:1116](../../../src/http/gscale_route_tests/rps_batch.rs#L1116) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |

## TST-0198

[`src/http/handlers/admin/combos.rs`](../../../src/http/handlers/admin/combos.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::combos::tests::combo_map_only_updates_preserve_typed_identity_and_physical_layout`:222](../../../src/http/handlers/admin/combos.rs#L222) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-008](../rules/plan.md#br-plan-008) |
| [`http::handlers::admin::combos::tests::combo_tooling_details_expose_layout_without_private_order_fields`:244](../../../src/http/handlers/admin/combos.rs#L244) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-007](../rules/plan.md#br-plan-007) |

## TST-0199

[`src/http/handlers/admin/production_maps/live_delta_tests.rs`](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::live_delta::tests::same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope`:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |
| [`http::handlers::admin::production_maps::live_delta::tests::live_noop_is_silent_but_next_material_delta_rebases_over_proven_steps`:116](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L116) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |
| [`http::handlers::admin::production_maps::live_delta::tests::scope_change_and_oversized_delta_require_canonical_resync`:175](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L175) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |

## TST-0200

[`src/http/handlers/admin/production_maps/material_link_requests.rs`](../../../src/http/handlers/admin/production_maps/material_link_requests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::material_link_requests::tests::material_link_worker_selection_limits_rolls_and_recipients`:348](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L348) | o‘tdi [E26](../test-runs.md#e26) | [BR-MATERIAL-006](../rules/material.md#br-material-006) |
| [`http::handlers::admin::production_maps::material_link_requests::tests::material_link_worker_selection_rejects_empty_duplicate_and_stale_rolls`:367](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L367) | o‘tdi [E24](../test-runs.md#e24) | [BR-MATERIAL-006](../rules/material.md#br-material-006) |

## TST-0201

[`src/http/handlers/admin/production_maps/order_page_list_tests.rs`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::order_page::list::tests::worker_pending_report_handoff_keeps_upstream_open_reports_in_newest_history_order`:52](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L52) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |
| [`http::handlers::admin::production_maps::order_page::list::tests::worker_list_keeps_report_prompts_and_freeze_guard_without_full_control_records`:104](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L104) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |
| [`http::handlers::admin::production_maps::order_page::list::tests::all_order_watermarks_preserve_occurrences_and_status_fallbacks_without_graph_on_wire`:226](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L226) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |
| [`http::handlers::admin::production_maps::order_page::list::tests::frozen_membership_survives_issue_colour_and_freeze_requested_stays_distinct`:316](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L316) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |
| [`http::handlers::admin::production_maps::order_page::list::tests::sequence_rows_allow_paused_reordering_but_keep_running_trial_and_frozen_guards`:361](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L361) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |
| [`http::handlers::admin::production_maps::order_page::list::tests::selected_machine_colours_preserve_global_safety_precedence`:385](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L385) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |
| [`http::handlers::admin::production_maps::order_page::list::tests::passed_preflight_requires_current_matching_hold_and_execution_state`:446](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L446) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |
| [`http::handlers::admin::production_maps::order_page::list::tests::free_pick_completed_occurrences_normalize_only_with_explicit_remaining_work`:508](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L508) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |

## TST-0202

[`src/http/handlers/admin/production_maps/page_live_tests.rs`](../../../src/http/handlers/admin/production_maps/page_live_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::page_live::tests::oversized_patches_require_resync_and_cached_variants_are_bounded`:71](../../../src/http/handlers/admin/production_maps/page_live_tests.rs#L71) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |

## TST-0203

[`src/http/handlers/admin/production_maps/queue_action_tests.rs`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::queue_actions::tests::legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not`:46](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L46) | o‘tdi [E28](../test-runs.md#e28) | [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`http::handlers::admin::production_maps::queue_actions::tests::legacy_output_paddon_is_validated_but_not_used_as_selection`:87](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L87) | o‘tdi [E29](../test-runs.md#e29) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |
| [`http::handlers::admin::production_maps::queue_actions::tests::qolip_scan_uses_canonical_tooling_policy_not_pechat_classification`:113](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L113) | o‘tdi [E29](../test-runs.md#e29) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`http::handlers::admin::production_maps::queue_actions::tests::queue_apparatus_identity_rejects_legacy_display_title`:153](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L153) | o‘tdi [E29](../test-runs.md#e29) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`http::handlers::admin::production_maps::queue_actions::tests::astatka_exceeding_rasxot_returns_stable_queue_error_code`:164](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L164) | o‘tdi [E29](../test-runs.md#e29) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |
| [`http::handlers::admin::production_maps::queue_actions::tests::legacy_queue_fields_normalize_once_at_the_http_boundary`:173](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L173) | o‘tdi [E29](../test-runs.md#e29) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`http::handlers::admin::production_maps::queue_actions::tests::material_scan_input_preserves_legacy_precedence_order_and_duplicates`:213](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L213) | o‘tdi [E29](../test-runs.md#e29) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |
| [`http::handlers::admin::production_maps::queue_actions::tests::queue_decision_requires_rezka_progress_metrics`:235](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L235) | o‘tdi [E29](../test-runs.md#e29) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |
| [`http::handlers::admin::production_maps::queue_actions::tests::rezka_freeze_safe_stop_uses_the_core_complete_output_rule`:254](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L254) | o‘tdi [E29](../test-runs.md#e29) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |
| [`http::handlers::admin::production_maps::queue_actions::tests::queue_decision_routes_explained_missing_output_to_admin_completion`:291](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L291) | o‘tdi [E29](../test-runs.md#e29) | [BR-CLOSE-005](../rules/close.md#br-close-005) |

## TST-0204

[`src/http/handlers/admin/production_maps/worker_snapshot.rs`](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::production_maps::worker_snapshot::tests::conditional_read_requires_exact_epoch_revision_and_assignment_scope`:332](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L332) | o‘tdi [E16](../test-runs.md#e16) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |
| [`http::handlers::admin::production_maps::worker_snapshot::tests::worker_projection_preserves_route_and_history_but_removes_other_orders`:353](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L353) | o‘tdi [E16](../test-runs.md#e16) | [BR-SYNC-002](../rules/sync.md#br-sync-002) |

## TST-0205

[`src/http/handlers/admin/system/inventory_live_tests.rs`](../../../src/http/handlers/admin/system/inventory_live_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::system::inventory_live::tests::inventory_live_delta_replaces_only_changed_rows_and_backfills_window`:6](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L6) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-008](../rules/stock.md#br-stock-008) |
| [`http::handlers::admin::system::inventory_live::tests::inventory_live_bounds_and_fingerprints_are_scope_and_query_sensitive`:31](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L31) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-008](../rules/stock.md#br-stock-008) |

## TST-0206

[`src/http/handlers/admin/training_inline_tests.rs`](../../../src/http/handlers/admin/training_inline_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::admin::training::tests::new_training_order_snapshots_rezka_frame_count`:158](../../../src/http/handlers/admin/training_inline_tests.rs#L158) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-002](../rules/train.md#br-train-002) |
| [`http::handlers::admin::training::tests::cold_glue_training_reuses_lamination_input_and_preserves_its_identity`:195](../../../src/http/handlers/admin/training_inline_tests.rs#L195) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-003](../rules/train.md#br-train-003) |
| [`http::handlers::admin::training::tests::laminatsiya_training_map_gets_virtual_bosma_input`:218](../../../src/http/handlers/admin/training_inline_tests.rs#L218) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-003](../rules/train.md#br-train-003) |
| [`http::handlers::admin::training::tests::rezka_training_map_gets_virtual_laminatsiya_input`:262](../../../src/http/handlers/admin/training_inline_tests.rs#L262) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-003](../rules/train.md#br-train-003) |
| [`http::handlers::admin::training::tests::training_input_batch_set_uses_partial_then_full_completion`:301](../../../src/http/handlers/admin/training_inline_tests.rs#L301) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-005](../rules/train.md#br-train-005) |
| [`http::handlers::admin::training::tests::training_input_qr_order_id_is_case_insensitive`:374](../../../src/http/handlers/admin/training_inline_tests.rs#L374) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-004](../rules/train.md#br-train-004) |
| [`http::handlers::admin::training::tests::training_selection_is_independent_of_display_rename`:387](../../../src/http/handlers/admin/training_inline_tests.rs#L387) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-001](../rules/train.md#br-train-001) |
| [`http::handlers::admin::training::tests::training_virtual_input_cannot_be_a_production_apparatus_id`:414](../../../src/http/handlers/admin/training_inline_tests.rs#L414) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-001](../rules/train.md#br-train-001) |
| [`http::handlers::admin::training::tests::unsupported_training_map_does_not_get_virtual_input`:431](../../../src/http/handlers/admin/training_inline_tests.rs#L431) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-003](../rules/train.md#br-train-003) |
| [`http::handlers::admin::training::tests::rezka_training_output_matches_production_frame_fan_out`:480](../../../src/http/handlers/admin/training_inline_tests.rs#L480) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-005](../rules/train.md#br-train-005) |
| [`http::handlers::admin::training::tests::intermediate_training_rezka_uses_configured_output_groups`:578](../../../src/http/handlers/admin/training_inline_tests.rs#L578) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-005](../rules/train.md#br-train-005) |
| [`http::handlers::admin::training::tests::rezka_training_output_requires_kadr_count_before_state_change`:638](../../../src/http/handlers/admin/training_inline_tests.rs#L638) | o‘tdi [E13](../test-runs.md#e13) | [BR-TRAIN-005](../rules/train.md#br-train-005) |

## TST-0207

[`src/http/handlers/calculate_image.rs`](../../../src/http/handlers/calculate_image.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::calculate_image::tests::order_image_is_stored_as_bounded_webp`:154](../../../src/http/handlers/calculate_image.rs#L154) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-004](../rules/plan.md#br-plan-004) |
| [`http::handlers::calculate_image::tests::small_order_image_is_not_upscaled`:170](../../../src/http/handlers/calculate_image.rs#L170) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-004](../rules/plan.md#br-plan-004) |
| [`http::handlers::calculate_image::tests::corrupt_upload_is_rejected`:178](../../../src/http/handlers/calculate_image.rs#L178) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-004](../rules/plan.md#br-plan-004) |

## TST-0208

[`src/http/handlers/material_catalog.rs`](../../../src/http/handlers/material_catalog.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::material_catalog::tests::batch_recipe_is_retained_and_cannot_follow_another_order_or_material`:221](../../../src/http/handlers/material_catalog.rs#L221) | o‘tdi [E11](../test-runs.md#e11) | [BR-BATCH-003](../rules/batch.md#br-batch-003) |

## TST-0209

[`src/http/handlers/preparation/orders_tests.rs`](../../../src/http/handlers/preparation/orders_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::preparation::orders::tests::preparation_cache_validates_metadata_and_shares_concurrent_forced_refreshes`:23](../../../src/http/handlers/preparation/orders_tests.rs#L23) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_live_uses_checkpoints_for_unrelated_production_revisions`:43](../../../src/http/handlers/preparation/orders_tests.rs#L43) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_live_delta_retains_exact_prefix_order_and_changed_positions`:63](../../../src/http/handlers/preparation/orders_tests.rs#L63) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_live_replaces_baselines_after_scope_or_server_changes`:98](../../../src/http/handlers/preparation/orders_tests.rs#L98) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_conditional_response_updates_metadata_without_resending_rows`:115](../../../src/http/handlers/preparation/orders_tests.rs#L115) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_order_cursor_rejects_scope_and_revision_reuse`:147](../../../src/http/handlers/preparation/orders_tests.rs#L147) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_order_query_is_bounded_and_responsibility_scope_is_stable`:161](../../../src/http/handlers/preparation/orders_tests.rs#L161) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`http::handlers::preparation::orders::tests::preparation_order_material_selection_uses_only_assigned_ids`:189](../../../src/http/handlers/preparation/orders_tests.rs#L189) | o‘tdi [E24](../test-runs.md#e24) | [BR-PREP-001](../rules/prep.md#br-prep-001) |

## TST-0210

[`src/http/handlers/preparation/production_journal_sync.rs`](../../../src/http/handlers/preparation/production_journal_sync.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::preparation::production_journal_sync::tests::journal_delta_keeps_the_ordered_window_and_only_sends_new_content`:236](../../../src/http/handlers/preparation/production_journal_sync.rs#L236) | o‘tdi [E13](../test-runs.md#e13) | [BR-SYNC-009](../rules/sync.md#br-sync-009) |

## TST-0211

[`src/http/handlers/raw_material_split.rs`](../../../src/http/handlers/raw_material_split.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::handlers::raw_material_split::tests::raw_material_split_reprint_uses_saved_child_name_gross_and_core`:238](../../../src/http/handlers/raw_material_split.rs#L238) | o‘tdi [E11](../test-runs.md#e11) | [BR-SPLIT-006](../rules/split.md#br-split-006) |

## TST-0212

[`src/http/rezka_route_tests.rs`](../../../src/http/rezka_route_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::rezka_route_tests::rezka_split_creates_repack_and_prints_output_qrs`:47](../../../src/http/rezka_route_tests.rs#L47) | o‘tdi [E11](../test-runs.md#e11) | [BR-SPLIT-007](../rules/split.md#br-split-007) |

## TST-0213

[`src/http/router/mobile/sales.rs`](../../../src/http/router/mobile/sales.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::router::mobile::sales::tests::sales_scope_allows_planning_and_rejects_operational_methods`:136](../../../src/http/router/mobile/sales.rs#L136) | o‘tdi [E03](../test-runs.md#e03) | [BR-ACCESS-006](../rules/access.md#br-access-006) |

## TST-0214

[`src/http/stock_entry_route_tests.rs`](../../../src/http/stock_entry_route_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::stock_entry_route_tests::stock_entry_lookup_rejects_wrong_method_like_go`:18](../../../src/http/stock_entry_route_tests.rs#L18) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-017](../rules/stock.md#br-stock-017) |
| [`http::stock_entry_route_tests::stock_entry_lookup_requires_barcode_like_go`:35](../../../src/http/stock_entry_route_tests.rs#L35) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-017](../rules/stock.md#br-stock-017) |
| [`http::stock_entry_route_tests::stock_entry_lookup_returns_payload_like_go`:48](../../../src/http/stock_entry_route_tests.rs#L48) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-017](../rules/stock.md#br-stock-017) |
| [`http::stock_entry_route_tests::stock_entry_lookup_maps_not_found_and_unavailable_like_go`:69](../../../src/http/stock_entry_route_tests.rs#L69) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-017](../rules/stock.md#br-stock-017) |

## TST-0215

[`src/store/calculate_order_store/tests.rs`](../../../src/store/calculate_order_store/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`store::calculate_order_store::tests::sales_can_read_admin_templates_and_their_images_without_mutating_them`:524](../../../src/store/calculate_order_store/tests.rs#L524) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-PLAN-003](../rules/plan.md#br-plan-003) · [BR-PLAN-004](../rules/plan.md#br-plan-004) |
| [`store::calculate_order_store::tests::brigader_quick_orders_share_admin_telegram_and_staff_templates_without_reassigning_owners`:564](../../../src/store/calculate_order_store/tests.rs#L564) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-PLAN-002](../rules/plan.md#br-plan-002) |

## TST-0216

[`src/telegram/alerts/tests.rs`](../../../src/telegram/alerts/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`telegram::alerts::tests::alerts_route_by_kind_and_survive_restart_and_retry_without_duplicates`:231](../../../src/telegram/alerts/tests.rs#L231) | o‘tdi [E23](../test-runs.md#e23) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |
| [`telegram::alerts::tests::unconfigured_role_does_not_send_and_deleted_notifier_clears_pending_alerts`:288](../../../src/telegram/alerts/tests.rs#L288) | o‘tdi [E23](../test-runs.md#e23) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |
