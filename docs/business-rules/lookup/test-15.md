# Testlar · 15

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-14.md) · [Keyingi](test-16.md)

## TST-0379

[`tests/preparation_formula_traceability.rs`](../../../tests/preparation_formula_traceability.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation_formula_recipe_survives_edits_and_follows_each_roll_and_history`:22](../../../tests/preparation_formula_traceability.rs#L22) | E0063 [E12](../test-runs.md#e12) | [BR-FORMULA-008](../rules/formula.md#br-formula-008) |

## TST-0380

[`tests/preparation_formula_variants.rs`](../../../tests/preparation_formula_variants.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`variant_names_are_required_and_normalized`:39](../../../tests/preparation_formula_variants.rs#L39) | E0063 [E07](../test-runs.md#e07) | [BR-FORMULA-003](../rules/formula.md#br-formula-003) |
| [`formula_reuse_requires_source_and_target_scope`:57](../../../tests/preparation_formula_variants.rs#L57) | E0063 [E07](../test-runs.md#e07) | [BR-FORMULA-006](../rules/formula.md#br-formula-006) |
| [`named_variants_persist_empty_and_isolate_screws_and_shares`:73](../../../tests/preparation_formula_variants.rs#L73) | E0063 [E07](../test-runs.md#e07) | [BR-FORMULA-003](../rules/formula.md#br-formula-003) · [BR-FORMULA-004](../rules/formula.md#br-formula-004) · [BR-FORMULA-006](../rules/formula.md#br-formula-006) |

## TST-0381

[`tests/preparation_material_estimates.rs`](../../../tests/preparation_material_estimates.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`repeated_material_layers_are_summed_and_actual_gsm_overrides_density`:41](../../../tests/preparation_material_estimates.rs#L41) | o‘tdi [E05](../test-runs.md#e05) | [BR-PREP-002](../rules/prep.md#br-prep-002) |
| [`incomplete_or_ambiguous_inputs_never_fall_back_to_entire_order_mass`:72](../../../tests/preparation_material_estimates.rs#L72) | o‘tdi [E05](../test-runs.md#e05) | [BR-PREP-002](../rules/prep.md#br-prep-002) |

## TST-0382

[`tests/preparation_material_management.rs`](../../../tests/preparation_material_management.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`own_material_list_rename_and_safe_delete`:57](../../../tests/preparation_material_management.rs#L57) | ignore, ishlatilmadi | [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) |

## TST-0383

[`tests/preparation_production_journal.rs`](../../../tests/preparation_production_journal.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages`:21](../../../tests/preparation_production_journal.rs#L21) | ignore, ishlatilmadi | [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-HISTORY-008](../rules/history.md#br-history-008) |

## TST-0384

[`tests/preparation_screw_shares.rs`](../../../tests/preparation_screw_shares.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`screw_shares_require_exact_hundred_and_unique_names`:32](../../../tests/preparation_screw_shares.rs#L32) | E0063 [E07](../test-runs.md#e07) | [BR-FORMULA-005](../rules/formula.md#br-formula-005) |
| [`screw_shares_migrate_persist_scope_and_update_atomically`:61](../../../tests/preparation_screw_shares.rs#L61) | E0063 [E07](../test-runs.md#e07) | [BR-FORMULA-005](../rules/formula.md#br-formula-005) |

## TST-0385

[`tests/preparation_warehouse_management.rs`](../../../tests/preparation_warehouse_management.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation_warehouse_ownership_atomicity_stock_and_rename`:40](../../../tests/preparation_warehouse_management.rs#L40) | ignore, ishlatilmadi | [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-013](../rules/prep.md#br-prep-013) |

## TST-0386

[`tests/qolip_catalog.rs`](../../../tests/qolip_catalog.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded`:333](../../../tests/qolip_catalog.rs#L333) | ignore, ishlatilmadi | [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) |

## TST-0387

[`tests/qolip_lock_scope.rs`](../../../tests/qolip_lock_scope.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_lamination_starts_from_wip_while_print_molds_remain_locked`:218](../../../tests/qolip_lock_scope.rs#L218) | ignore, ishlatilmadi | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) |
| [`postgres_lamination_preserves_historical_set_without_revalidating_the_tooling_catalog`:331](../../../tests/qolip_lock_scope.rs#L331) | ignore, ishlatilmadi | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) |
| [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically`:450](../../../tests/qolip_lock_scope.rs#L450) | ignore, ishlatilmadi | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) |

## TST-0388

[`tests/queue_commit_invalidation.rs`](../../../tests/queue_commit_invalidation.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`successful_start_invalidates_once`:254](../../../tests/queue_commit_invalidation.rs#L254) | o‘tdi [E09](../test-runs.md#e09) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`committed_start_invalidates_even_when_response_status_read_fails`:271](../../../tests/queue_commit_invalidation.rs#L271) | o‘tdi [E09](../test-runs.md#e09) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`committed_start_invalidates_before_response_read_can_be_cancelled`:299](../../../tests/queue_commit_invalidation.rs#L299) | o‘tdi [E09](../test-runs.md#e09) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`rejected_actions_do_not_invalidate_or_persist`:333](../../../tests/queue_commit_invalidation.rs#L333) | o‘tdi [E09](../test-runs.md#e09) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |

## TST-0389

[`tests/queue_opening_projection.rs`](../../../tests/queue_opening_projection.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`complete_queue_controls_and_store_reads_match_original_library`:305](../../../tests/queue_opening_projection.rs#L305) | yiqildi [E02](../test-runs.md#e02) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) |

## TST-0390

[`tests/raw_material_paddons.rs`](../../../tests/raw_material_paddons.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`both_roles_receive_only_their_paddons_and_read_live_stock`:52](../../../tests/raw_material_paddons.rs#L52) | ignore, ishlatilmadi | [BR-PADDON-012](../rules/paddon.md#br-paddon-012) · [BR-PADDON-013](../rules/paddon.md#br-paddon-013) · [BR-PADDON-014](../rules/paddon.md#br-paddon-014) · [BR-PADDON-015](../rules/paddon.md#br-paddon-015) · [BR-PREP-012](../rules/prep.md#br-prep-012) |

## TST-0391

[`tests/resume_re_pause.rs`](../../../tests/resume_re_pause.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`wip_production_times_survive_session_updates_and_all_history_reads`:212](../../../tests/resume_re_pause.rs#L212) | ignore, ishlatilmadi | [BR-HISTORY-001](../rules/history.md#br-history-001) |
| [`re_pause_preserves_outputs_retries_and_repeated_resumes`:328](../../../tests/resume_re_pause.rs#L328) | ignore, ishlatilmadi | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session`:392](../../../tests/resume_re_pause.rs#L392) | ignore, ishlatilmadi | [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run`:456](../../../tests/resume_re_pause.rs#L456) | ignore, ishlatilmadi | [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`re_pause_and_output_race_commits_exactly_one_effect`:656](../../../tests/resume_re_pause.rs#L656) | ignore, ishlatilmadi | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |

## TST-0392

[`tests/rezka_wip_completion_waste.rs`](../../../tests/rezka_wip_completion_waste.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`wip_times_preserve_partial_roll_through_freeze_and_new_roll_starts_on_resume`:239](../../../tests/rezka_wip_completion_waste.rs#L239) | o‘tdi [E05](../test-runs.md#e05) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`wip_times_seed_legacy_resume_clock_before_freeze_discards_checkpoint`:328](../../../tests/rezka_wip_completion_waste.rs#L328) | o‘tdi [E05](../test-runs.md#e05) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later`:365](../../../tests/rezka_wip_completion_waste.rs#L365) | o‘tdi [E05](../test-runs.md#e05) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |
| [`intermediate_rezka_defers_waste_until_its_last_wip`:531](../../../tests/rezka_wip_completion_waste.rs#L531) | o‘tdi [E05](../test-runs.md#e05) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |
| [`final_rezka_preserves_its_last_wip_waste_report`:536](../../../tests/rezka_wip_completion_waste.rs#L536) | o‘tdi [E05](../test-runs.md#e05) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |
| [`intermediate_rezka_defers_waste_while_upstream_is_open`:541](../../../tests/rezka_wip_completion_waste.rs#L541) | o‘tdi [E05](../test-runs.md#e05) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |
| [`next_roll_does_not_erase_or_repeat_issue_cycle_waste`:593](../../../tests/rezka_wip_completion_waste.rs#L593) | o‘tdi [E05](../test-runs.md#e05) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |

## TST-0393

[`tests/rps_batch_codes.rs`](../../../tests/rps_batch_codes.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`service_generates_batch_code_once_and_preserves_it_through_stop`:111](../../../tests/rps_batch_codes.rs#L111) | o‘tdi [E08](../test-runs.md#e08) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |

## TST-0394

[`tests/scoped_freeze.rs`](../../../tests/scoped_freeze.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable`:262](../../../tests/scoped_freeze.rs#L262) | o‘tdi [E05](../test-runs.md#e05) | [BR-RUN-004](../rules/run.md#br-run-004) |
| [`admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes`:424](../../../tests/scoped_freeze.rs#L424) | o‘tdi [E05](../test-runs.md#e05) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop`:520](../../../tests/scoped_freeze.rs#L520) | o‘tdi [E05](../test-runs.md#e05) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`global_cancel_after_one_safe_stop_restores_only_stopped_work`:585](../../../tests/scoped_freeze.rs#L585) | o‘tdi [E05](../test-runs.md#e05) | [BR-MAP-004](../rules/map.md#br-map-004) |
| [`explicit_stage_identity_never_freezes_a_different_route_occurrence`:657](../../../tests/scoped_freeze.rs#L657) | o‘tdi [E05](../test-runs.md#e05) | [BR-MAP-003](../rules/map.md#br-map-003) |

## TST-0395

[`tests/template_plan_contract.rs`](../../../tests/template_plan_contract.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`explicit_cut_plan_mismatch_has_node_details_and_no_writes`:125](../../../tests/template_plan_contract.rs#L125) | yiqildi [E10](../test-runs.md#e10) | [BR-MAP-006](../rules/map.md#br-map-006) |
| [`template_identity_cannot_be_retargeted_by_id_or_code`:174](../../../tests/template_plan_contract.rs#L174) | o‘tdi [E09](../test-runs.md#e09) | [BR-PLAN-002](../rules/plan.md#br-plan-002) |
| [`sqlite_parallel_store_instances_cannot_replace_another_owner`:181](../../../tests/template_plan_contract.rs#L181) | o‘tdi [E09](../test-runs.md#e09) | [BR-PLAN-002](../rules/plan.md#br-plan-002) |
| [`cutting_plans_preserve_custom_groups_and_reject_invalid_values_on_all_nodes`:335](../../../tests/template_plan_contract.rs#L335) | o‘tdi [E09](../test-runs.md#e09) | [BR-MAP-006](../rules/map.md#br-map-006) |
| [`paused_rezka_http_resume_reuses_session_and_keeps_wip_ownership`:639](../../../tests/template_plan_contract.rs#L639) | o‘tdi [E09](../test-runs.md#e09) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`postgres_paused_rezka_http_resume_preserves_persistent_input`:651](../../../tests/template_plan_contract.rs#L651) | ignored [E09](../test-runs.md#e09) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |

## TST-0396

[`tests/temporary_pause.rs`](../../../tests/temporary_pause.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`urgent_order_output_does_not_close_or_restart_the_temporarily_removed_roll`:208](../../../tests/temporary_pause.rs#L208) | o‘tdi [E02](../test-runs.md#e02) | [BR-PAUSE-004](../rules/pause.md#br-pause-004) |
| [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders`:309](../../../tests/temporary_pause.rs#L309) | o‘tdi [E02](../test-runs.md#e02) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move`:377](../../../tests/temporary_pause.rs#L377) | o‘tdi [E02](../test-runs.md#e02) | [BR-PAUSE-004](../rules/pause.md#br-pause-004) |
| [`paused_order_moves_around_a_running_neighbor_without_crossing_its_barrier`:406](../../../tests/temporary_pause.rs#L406) | o‘tdi [E02](../test-runs.md#e02) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) |
| [`current_first_order_can_start_after_its_color_preflight_passes`:434](../../../tests/temporary_pause.rs#L434) | o‘tdi [E02](../test-runs.md#e02) | [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-002](../rules/run.md#br-run-002) · [BR-RUN-003](../rules/run.md#br-run-003) |
| [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order`:489](../../../tests/temporary_pause.rs#L489) | o‘tdi [E02](../test-runs.md#e02) | [BR-QUEUE-003](../rules/queue.md#br-queue-003) |
| [`temporary_pause_revalidates_worker_assignment_token_and_frozen_state`:522](../../../tests/temporary_pause.rs#L522) | o‘tdi [E02](../test-runs.md#e02) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |
| [`repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output`:642](../../../tests/temporary_pause.rs#L642) | o‘tdi [E02](../test-runs.md#e02) | [BR-PAUSE-001](../rules/pause.md#br-pause-001) |
| [`rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle`:704](../../../tests/temporary_pause.rs#L704) | o‘tdi [E02](../test-runs.md#e02) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |
| [`temporary_stop_seeds_legacy_resumed_roll_clock_before_removing_its_checkpoint`:798](../../../tests/temporary_pause.rs#L798) | o‘tdi [E02](../test-runs.md#e02) | [BR-PAUSE-004](../rules/pause.md#br-pause-004) |

## TST-0397

[`tests/temporary_pause/capacity.rs`](../../../tests/temporary_pause/capacity.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`capacity::resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer`:84](../../../tests/temporary_pause/capacity.rs#L84) | o‘tdi [E02](../test-runs.md#e02) | [BR-QUEUE-007](../rules/queue.md#br-queue-007) |

## TST-0398

[`tests/temporary_pause_postgres.rs`](../../../tests/temporary_pause_postgres.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`temporary_pause_http_checks_assignment_and_rejects_measurements`:641](../../../tests/temporary_pause_postgres.rs#L641) | ignore, ishlatilmadi | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |
| [`temporary_pause_and_reorder_preserve_raw_stock_and_recheck_reservation_on_resume`:763](../../../tests/temporary_pause_postgres.rs#L763) | ignore, ishlatilmadi | [BR-PAUSE-004](../rules/pause.md#br-pause-004) |

## TST-0399

[`tests/warehouse_qr.rs`](../../../tests/warehouse_qr.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`warehouse_wip_snapshot_rejects_every_nonreceivable_state`:164](../../../tests/warehouse_qr.rs#L164) | o‘tdi [E09](../test-runs.md#e09) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) |
| [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded`:204](../../../tests/warehouse_qr.rs#L204) | o‘tdi [E09](../test-runs.md#e09) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) |
| [`warehouse_wip_rejects_duplicate_qr_and_postscan_corrections`:313](../../../tests/warehouse_qr.rs#L313) | o‘tdi [E09](../test-runs.md#e09) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) |
| [`warehouse_wip_independent_services_recover_one_persisted_receipt`:357](../../../tests/warehouse_qr.rs#L357) | o‘tdi [E09](../test-runs.md#e09) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) |

## TST-0400

[`tests/waste_bin_options.rs`](../../../tests/waste_bin_options.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`receiver_can_configure_bins_with_apparatuses_and_no_operator_selection`:119](../../../tests/waste_bin_options.rs#L119) | o‘tdi [E08](../test-runs.md#e08) | [BR-WASTE-003](../rules/waste.md#br-waste-003) |

## TST-0401

[`tests/waste_warehouse.rs`](../../../tests/waste_warehouse.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history`:83](../../../tests/waste_warehouse.rs#L83) | ignore, ishlatilmadi | [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-003](../rules/waste.md#br-waste-003) · [BR-WASTE-004](../rules/waste.md#br-waste-004) · [BR-WASTE-008](../rules/waste.md#br-waste-008) · [BR-WASTE-009](../rules/waste.md#br-waste-009) |

## TST-0402

[`tests/wip_producer_history.rs`](../../../tests/wip_producer_history.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output`:116](../../../tests/wip_producer_history.rs#L116) | o‘tdi [E05](../test-runs.md#e05) | [BR-WIP-005](../rules/wip.md#br-wip-005) |
| [`postgres_producer_history_filters_before_limit_and_pages_to_old_free_output`:122](../../../tests/wip_producer_history.rs#L122) | ignored [E05](../test-runs.md#e05) | [BR-WIP-005](../rules/wip.md#br-wip-005) |

## TST-0403

[`tests/work_reactivation.rs`](../../../tests/work_reactivation.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`rezka_master_can_reopen_and_reclose_eligible_cutting_work`:323](../../../tests/work_reactivation.rs#L323) | ignore, ishlatilmadi | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`reactivation_preserves_history_reserves_wip_and_retries_once`:390](../../../tests/work_reactivation.rs#L390) | ignore, ishlatilmadi | [BR-CLOSE-002](../rules/close.md#br-close-002) |
| [`reactivation_rejects_stale_unassigned_busy_and_final_closure`:531](../../../tests/work_reactivation.rs#L531) | ignore, ishlatilmadi | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`reactivation_compensates_material_consumption_without_duplicate_stock`:603](../../../tests/work_reactivation.rs#L603) | ignore, ishlatilmadi | [BR-CLOSE-002](../rules/close.md#br-close-002) |
| [`opening_wip_reactivation_validates_intake_status_and_exact_route`:768](../../../tests/work_reactivation.rs#L768) | ignore, ishlatilmadi | [BR-CLOSE-003](../rules/close.md#br-close-003) |
| [`cutting_continuation_records_frames_and_releases_previous_output_once`:853](../../../tests/work_reactivation.rs#L853) | ignore, ishlatilmadi | [BR-CLOSE-003](../rules/close.md#br-close-003) |
| [`http_reactivation_retry_after_another_completion_acknowledges_original_receipt`:930](../../../tests/work_reactivation.rs#L930) | ignore, ishlatilmadi | [BR-CLOSE-002](../rules/close.md#br-close-002) |

## TST-0404

[`tests/work_reactivation/continuation.rs`](../../../tests/work_reactivation/continuation.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`lamination_downstream_claim_after_preview_does_not_invalidate_input_continuation`:273](../../../tests/work_reactivation/continuation.rs#L273) | ignore, ishlatilmadi | [BR-CLOSE-003](../rules/close.md#br-close-003) |
| [`assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token`:321](../../../tests/work_reactivation/continuation.rs#L321) | ignore, ishlatilmadi | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`lamination_zero_leftover_completion_requires_a_new_input_without_restoring_consumed_roll`:621](../../../tests/work_reactivation/continuation.rs#L621) | ignore, ishlatilmadi | [BR-CLOSE-003](../rules/close.md#br-close-003) |
| [`lamination_missing_remainder_evidence_reopens_inputless_without_reclaiming_old_stock`:800](../../../tests/work_reactivation/continuation.rs#L800) | ignore, ishlatilmadi | [BR-CLOSE-003](../rules/close.md#br-close-003) |

## TST-0405

[`tests/work_reactivation/lamination_labels.rs`](../../../tests/work_reactivation/lamination_labels.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`two_kg_fields_commit_pause_and_complete_with_original_wip_and_stable_retry`:5](../../../tests/work_reactivation/lamination_labels.rs#L5) | ignore, ishlatilmadi | [BR-HISTORY-011](../rules/history.md#br-history-011) |
