# Testlar · 03

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-02.md) · [Keyingi](test-04.md)

## TST-0055

[`src/core/production_map/tests/progress_qr_lineage.rs`](../../../src/core/production_map/tests/progress_qr_lineage.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::progress_qr_lineage::progress_qr_report_excludes_split_siblings_and_same_order_histories`:88](../../../src/core/production_map/tests/progress_qr_lineage.rs#L88) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::progress_qr_lineage::progress_qr_report_includes_real_merge_contributors_without_their_other_outputs`:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |
| [`core::production_map::tests::service_flow::progress_qr_lineage::progress_qr_report_never_infers_legacy_merge_outputs_from_shared_session`:219](../../../src/core/production_map/tests/progress_qr_lineage.rs#L219) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::progress_qr_lineage::progress_qr_report_marks_missing_legacy_provenance_without_order_fallback`:257](../../../src/core/production_map/tests/progress_qr_lineage.rs#L257) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::progress_qr_lineage::progress_qr_report_accepts_single_session_input_evidence_and_flags_cycles`:278](../../../src/core/production_map/tests/progress_qr_lineage.rs#L278) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::progress_qr_lineage::qr_resources_follow_exact_merge_sessions_without_other_outputs_or_live_assignments`:320](../../../src/core/production_map/tests/progress_qr_lineage.rs#L320) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::progress_qr_lineage::qr_resources_survive_validated_start_pause_resume_and_complete`:421](../../../src/core/production_map/tests/progress_qr_lineage.rs#L421) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |

## TST-0056

[`src/core/production_map/tests/qolip_returns.rs`](../../../src/core/production_map/tests/qolip_returns.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::qolip_returns::physical_qolip_return_requires_full_reacquisition_before_resuming`:8](../../../src/core/production_map/tests/qolip_returns.rs#L8) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) |

## TST-0057

[`src/core/production_map/tests/queue_controls.rs`](../../../src/core/production_map/tests/queue_controls.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::queue_controls::free_pick_rezka_exposes_start_for_waiting_lamination_wip_outside_queue_head`:13](../../../src/core/production_map/tests/queue_controls.rs#L13) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::tests::queue_controls::strict_rezka_rejects_waiting_lamination_wip_outside_queue_head`:18](../../../src/core/production_map/tests/queue_controls.rs#L18) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |

## TST-0058

[`src/core/production_map/tests/queue_reorder.rs`](../../../src/core/production_map/tests/queue_reorder.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::queue_reorder::reorder_respects_running_and_preflight_barriers_but_not_paused_work`:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-005](../rules/queue.md#br-queue-005) |
| [`core::production_map::tests::queue_reorder::reorder_command_retry_is_durable_and_does_not_undo_a_later_move`:286](../../../src/core/production_map/tests/queue_reorder.rs#L286) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) |
| [`core::production_map::tests::queue_reorder::reorder_version_is_apparatus_scoped_and_freeze_or_start_invalidates_it`:338](../../../src/core/production_map/tests/queue_reorder.rs#L338) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) |

## TST-0059

[`src/core/production_map/tests/requeued_transfer.rs`](../../../src/core/production_map/tests/requeued_transfer.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::requeued_transfer::requeued_transfer_preserves_pending_session_output_materials_and_resume`:31](../../../src/core/production_map/tests/requeued_transfer.rs#L31) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::requeued_transfer::requeued_transfer_does_not_accept_an_unmarked_pending_session`:238](../../../src/core/production_map/tests/requeued_transfer.rs#L238) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::requeued_transfer::requeued_transfer_keeps_legacy_paused_receipts_readable`:271](../../../src/core/production_map/tests/requeued_transfer.rs#L271) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |

## TST-0060

[`src/core/production_map/tests/resume_work_session.rs`](../../../src/core/production_map/tests/resume_work_session.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::resume_work_session::print_resume_preserves_waiting_outputs_across_multiple_cycles`:200](../../../src/core/production_map/tests/resume_work_session.rs#L200) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::resume_work_session::print_resume_while_lamination_is_using_its_output`:205](../../../src/core/production_map/tests/resume_work_session.rs#L205) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::resume_work_session::print_resume_after_lamination_processed_its_output`:210](../../../src/core/production_map/tests/resume_work_session.rs#L210) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::resume_work_session::lamination_resume_keeps_its_input_while_rezka_uses_its_output`:232](../../../src/core/production_map/tests/resume_work_session.rs#L232) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::resume_work_session::lamination_resume_rejects_missing_unowned_or_finished_input`:307](../../../src/core/production_map/tests/resume_work_session.rs#L307) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::resume_work_session::opening_wip_resume_preserves_input_and_downstream_output`:371](../../../src/core/production_map/tests/resume_work_session.rs#L371) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |

## TST-0061

[`src/core/production_map/tests/service_flow.rs`](../../../src/core/production_map/tests/service_flow.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::rezka_bobina_validation_checks_the_batch_before_persisting`:263](../../../src/core/production_map/tests/service_flow.rs#L263) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |
| [`core::production_map::tests::service_flow::queue_preflight_overlaps_independent_reads_without_relaxing_state_checks`:414](../../../src/core/production_map/tests/service_flow.rs#L414) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::first_stage_completion_keeps_order_available_for_raw_material_assignment`:718](../../../src/core/production_map/tests/service_flow.rs#L718) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |
| [`core::production_map::tests::service_flow::paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically`:869](../../../src/core/production_map/tests/service_flow.rs#L869) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state`:1061](../../../src/core/production_map/tests/service_flow.rs#L1061) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::apparatus_transfer_preserves_parent_wip_lineage`:1164](../../../src/core/production_map/tests/service_flow.rs#L1164) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::flexo_transfer_uses_the_same_path_as_other_pechat`:1228](../../../src/core/production_map/tests/service_flow.rs#L1228) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::normal_move_rejects_started_order_and_requires_pause_transfer`:1266](../../../src/core/production_map/tests/service_flow.rs#L1266) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |
| [`core::production_map::tests::service_flow::queue_action_controls_are_backend_owned_for_each_order_state`:1543](../../../src/core/production_map/tests/service_flow.rs#L1543) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::raw_material_state_policy_requires_only_staged_scan_before_start`:1622](../../../src/core/production_map/tests/service_flow.rs#L1622) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |
| [`core::production_map::tests::service_flow::additional_raw_material_is_only_received_by_assigned_worker_while_order_is_active`:1955](../../../src/core/production_map/tests/service_flow.rs#L1955) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-005](../rules/material.md#br-material-005) |
| [`core::production_map::tests::service_flow::raw_material_assignment_returns_choices_and_accepts_selected_apparatus`:2187](../../../src/core/production_map/tests/service_flow.rs#L2187) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |
| [`core::production_map::tests::service_flow::raw_material_requirement_group_accepts_alternative_item_group`:2278](../../../src/core/production_map/tests/service_flow.rs#L2278) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |
| [`core::production_map::tests::service_flow::raw_material_requirement_groups_need_distinct_scanned_materials`:2348](../../../src/core/production_map/tests/service_flow.rs#L2348) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |
| [`core::production_map::tests::service_flow::free_pick_laminatsiya_pause_switch_keeps_wip_and_blocks_only_running_work`:2440](../../../src/core/production_map/tests/service_flow.rs#L2440) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::paused_next_order_resumes_after_previous_order_completed`:2552](../../../src/core/production_map/tests/service_flow.rs#L2552) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::final_stage_pause_output_is_finished_goods_while_work_resumes`:2633](../../../src/core/production_map/tests/service_flow.rs#L2633) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-006](../rules/run.md#br-run-006) |
| [`core::production_map::tests::service_flow::bosma_strict_sequence_uses_current_priority_for_start_and_resume`:2887](../../../src/core/production_map/tests/service_flow.rs#L2887) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::tests::service_flow::bosma_strict_sequence_rejects_stale_start_and_resume`:2989](../../../src/core/production_map/tests/service_flow.rs#L2989) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::tests::service_flow::bosma_closing_does_not_duplicate_or_reclaim_output_or_stop_another_order`:3030](../../../src/core/production_map/tests/service_flow.rs#L3030) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-HISTORY-009](../rules/history.md#br-history-009) |
| [`core::production_map::tests::service_flow::bosma_closing_rejects_resumed_stale_and_output_bearing_requests`:3065](../../../src/core/production_map/tests/service_flow.rs#L3065) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-HISTORY-009](../rules/history.md#br-history-009) |
| [`core::production_map::tests::service_flow::first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya`:3097](../../../src/core/production_map/tests/service_flow.rs#L3097) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::laminatsiya_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove`:3211](../../../src/core/production_map/tests/service_flow.rs#L3211) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`core::production_map::tests::service_flow::cold_glue_worker_handoff_keeps_roll_in_apparatus_until_continue_or_remove`:3216](../../../src/core/production_map/tests/service_flow.rs#L3216) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`core::production_map::tests::service_flow::laminatsiya_with_unresolvable_previous_stage_cannot_start`:3493](../../../src/core/production_map/tests/service_flow.rs#L3493) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::laminatsiya_complete_requires_previous_stage_qr`:3547](../../../src/core/production_map/tests/service_flow.rs#L3547) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-007](../rules/run.md#br-run-007) |
| [`core::production_map::tests::service_flow::downstream_pause_resume_preserves_original_input_until_complete`:3633](../../../src/core/production_map/tests/service_flow.rs#L3633) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::rezka_resume_preserves_output_frames_and_the_scanned_input_wip`:3768](../../../src/core/production_map/tests/service_flow.rs#L3768) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::resume_without_resumable_wip_keeps_queue_paused`:4052](../../../src/core/production_map/tests/service_flow.rs#L4052) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`core::production_map::tests::service_flow::laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor`:4114](../../../src/core/production_map/tests/service_flow.rs#L4114) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-010](../rules/history.md#br-history-010) |
| [`core::production_map::tests::service_flow::downstream_start_accepts_previous_stage_output_after_producer_resumes`:4285](../../../src/core/production_map/tests/service_flow.rs#L4285) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::alternative_start_claims_only_the_scanned_wip_and_preserves_peer_visibility`:4738](../../../src/core/production_map/tests/service_flow.rs#L4738) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::progress_qr_report_uses_child_batch_as_current_even_when_scanned_batch_sorts_first`:5380](../../../src/core/production_map/tests/service_flow.rs#L5380) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::progress_qr_report_keeps_lineage_when_order_has_more_than_500_batches`:5431](../../../src/core/production_map/tests/service_flow.rs#L5431) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::tests::service_flow::roll_complete_final_output_can_be_received_as_finished_goods`:5498](../../../src/core/production_map/tests/service_flow.rs#L5498) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-006](../rules/run.md#br-run-006) |
| [`core::production_map::tests::service_flow::opening_wip_snapshot_uses_the_same_final_roll_rule_as_completion`:6066](../../../src/core/production_map/tests/service_flow.rs#L6066) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |

## TST-0062

[`src/core/production_map/tests/service_flow_rezka_astatka.rs`](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::rezka_astatka::rezka_astatka_uses_the_execution_stage_in_every_work_state`:4](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) |
| [`core::production_map::tests::service_flow::rezka_astatka::rezka_astatka_retry_is_one_report_and_distinct_reports_still_add`:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-REZKA-006](../rules/rezka.md#br-rezka-006) |
| [`core::production_map::tests::service_flow::rezka_astatka::rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation`:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) |

## TST-0063

[`src/core/production_map/tests/service_flow_wip_route_continuity.rs`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::wip_route_continuity::repeated_lamination_target_keeps_exact_pin_through_handoff_remove_and_resume`:227](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L227) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`core::production_map::tests::service_flow::wip_route_continuity::repeated_laminator_source_controls_start_and_linked_completion_use_the_exact_later_occurrence`:366](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L366) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::tests::service_flow::wip_route_continuity::repeated_cut_apparatus_old_qr_starts_only_at_the_later_alternative_occurrence`:458](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L458) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence`:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |
| [`core::production_map::tests::service_flow::wip_route_continuity::edited_destination_old_physical_qr_previews_repeatedly_and_completes_at_pinned_cut2`:590](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L590) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::old_destination_two_alternative_workers_cannot_claim_the_same_roll`:711](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L711) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::alternative_apparatus_on_same_order_starts_without_waiting_for_peer_roll`:758](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L758) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::qr_only_and_explicit_batch_claims_share_the_same_roll_guard`:783](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L783) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::map_save_protects_waiting_route_from_ambiguous_or_deleted_producer_edit`:800](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L800) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::already_edited_legacy_map_with_deleted_producer_reports_precise_route_error`:849](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L849) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::valid_explicit_destination_is_not_broadened_to_an_unrelated_cutting_branch`:878](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L878) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::stale_destination_cannot_recover_an_already_owned_or_processed_physical_roll`:933](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L933) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::tests::service_flow::wip_route_continuity::remapped_wip_keeps_worker_assignment_and_strict_sequence_restrictions`:982](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L982) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |

## TST-0064

[`src/core/production_map/tests/temporary_pause_latency.rs`](../../../src/core/production_map/tests/temporary_pause_latency.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::temporary_pause_latency::temporary_pause_does_not_wait_for_another_apparatus`:51](../../../src/core/production_map/tests/temporary_pause_latency.rs#L51) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |
| [`core::production_map::tests::service_flow::temporary_pause_latency::temporary_pause_still_waits_for_its_own_apparatus`:74](../../../src/core/production_map/tests/temporary_pause_latency.rs#L74) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |
| [`core::production_map::tests::service_flow::temporary_pause_latency::temporary_pause_still_waits_for_broad_map_or_freeze_mutations`:107](../../../src/core/production_map/tests/temporary_pause_latency.rs#L107) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |

## TST-0065

[`src/core/production_map/transfer/service_tests.rs`](../../../src/core/production_map/transfer/service_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_transfer::tests::exact_id_transfer_reassigns_identity_and_keeps_target_display_snapshot`:29](../../../src/core/production_map/transfer/service_tests.rs#L29) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::service_transfer::tests::transfer_identity_is_independent_of_display_rename`:48](../../../src/core/production_map/transfer/service_tests.rs#L48) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::service_transfer::tests::transfer_rejects_title_only_and_mismatched_identity`:63](../../../src/core/production_map/transfer/service_tests.rs#L63) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |

## TST-0066

[`src/core/production_map/wip_route_tests.rs`](../../../src/core/production_map/wip_route_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::wip_route::tests::stale_destination_resolves_exact_reported_group_without_changing_printed_identity`:32](../../../src/core/production_map/wip_route_tests.rs#L32) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::explicit_valid_target_is_preserved_even_with_other_future_branch`:46](../../../src/core/production_map/wip_route_tests.rs#L46) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::missing_or_replaced_producer_identity_is_never_guessed`:65](../../../src/core/production_map/wip_route_tests.rs#L65) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::multiple_immediate_logical_stages_are_ambiguous`:85](../../../src/core/production_map/wip_route_tests.rs#L85) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::destination_requires_original_canonical_membership_not_a_title_or_operation`:95](../../../src/core/production_map/wip_route_tests.rs#L95) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::repeated_canonical_destination_cannot_choose_an_occurrence`:110](../../../src/core/production_map/wip_route_tests.rs#L110) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::claimed_processed_or_dirty_waiting_roll_is_not_rerouted`:120](../../../src/core/production_map/wip_route_tests.rs#L120) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::missing_destination_from_map_extension_remains_supported_with_exact_source`:141](../../../src/core/production_map/wip_route_tests.rs#L141) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::route_save_guard_allows_safe_conversion_and_rejects_orphaning`:154](../../../src/core/production_map/wip_route_tests.rs#L154) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::claimed_route_pin_is_not_replaced_by_a_later_equivalent_machine`:187](../../../src/core/production_map/wip_route_tests.rs#L187) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::representative_edge_exposes_all_canonical_peers_in_the_successor_group`:215](../../../src/core/production_map/wip_route_tests.rs#L215) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::claimed_consumer_survives_removal_of_an_unused_original_alternative`:225](../../../src/core/production_map/wip_route_tests.rs#L225) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::consumed_legacy_canonical_pair_identifies_an_existing_route_without_remapping`:257](../../../src/core/production_map/wip_route_tests.rs#L257) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::wip_route::tests::unpinned_active_input_protects_its_actual_consumer_in_the_exact_group`:290](../../../src/core/production_map/wip_route_tests.rs#L290) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-001](../rules/wip.md#br-wip-001) |

## TST-0067

[`src/core/qolip/mileage.rs`](../../../src/core/qolip/mileage.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::qolip::mileage::tests::first_return_activates_and_retry_does_not_reset`:173](../../../src/core/qolip/mileage.rs#L173) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |
| [`core::qolip::mileage::tests::each_mold_gets_full_meter_and_only_returned_mold_resets`:193](../../../src/core/qolip/mileage.rs#L193) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |
| [`core::qolip::mileage::tests::pre_tracking_output_never_backfills_on_correction`:235](../../../src/core/qolip/mileage.rs#L235) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |

## TST-0068

[`src/core/qolip/normalize_inline_tests.rs`](../../../src/core/qolip/normalize_inline_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::qolip::normalize::tests::normalize_location_requires_numeric_size_and_column_range`:20](../../../src/core/qolip/normalize_inline_tests.rs#L20) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) |

## TST-0069

[`src/core/qolip/paddons.rs`](../../../src/core/qolip/paddons.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::qolip::paddons::tests::refuses_stale_unversioned_actions`:245](../../../src/core/qolip/paddons.rs#L245) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`core::qolip::paddons::tests::canonicalizes_physical_selection`:251](../../../src/core/qolip/paddons.rs#L251) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`core::qolip::paddons::tests::archive_restore_requires_visit_identity`:258](../../../src/core/qolip/paddons.rs#L258) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`core::qolip::paddons::tests::unknown_actions_and_empty_selection_fail`:264](../../../src/core/qolip/paddons.rs#L264) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`core::qolip::paddons::tests::delete_requires_a_current_revision`:269](../../../src/core/qolip/paddons.rs#L269) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`core::qolip::paddons::tests::validates_archive_calendar_dates_and_order`:276](../../../src/core/qolip/paddons.rs#L276) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |

## TST-0070

[`src/core/qolip/rework_tests.rs`](../../../src/core/qolip/rework_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::qolip::rework_tests::rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits`:90](../../../src/core/qolip/rework_tests.rs#L90) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |
| [`core::qolip::rework_tests::rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set`:164](../../../src/core/qolip/rework_tests.rs#L164) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) |
| [`core::qolip::rework_tests::rework_preserves_home_stock_and_legacy_identity_without_phantom_return_copies`:232](../../../src/core/qolip/rework_tests.rs#L232) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) |
| [`core::qolip::rework_tests::rework_batch_validation_is_atomic_and_retries_recheck_warehouse_scope`:303](../../../src/core/qolip/rework_tests.rs#L303) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) |
| [`core::qolip::rework_tests::rework_concurrent_send_only_opens_one_visit`:330](../../../src/core/qolip/rework_tests.rs#L330) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) |

## TST-0071

[`src/core/qolip/service_tests.rs`](../../../src/core/qolip/service_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::qolip::service_tests::multi_product_requires_a_complete_shared_mold_set`:60](../../../src/core/qolip/service_tests.rs#L60) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`core::qolip::service_tests::exact_product_lookup_is_independent_of_catalog_pages`:85](../../../src/core/qolip/service_tests.rs#L85) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) |
| [`core::qolip::service_tests::batch_product_spec_save_is_atomic`:145](../../../src/core/qolip/service_tests.rs#L145) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) |
| [`core::qolip::service_tests::order_start_accepts_existing_checkout_for_same_worker`:356](../../../src/core/qolip/service_tests.rs#L356) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`core::qolip::service_tests::checkouts_without_block_are_limited_to_assigned_blocks`:454](../../../src/core/qolip/service_tests.rs#L454) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) |

## TST-0072

[`src/core/raw_material_split_tests.rs`](../../../src/core/raw_material_split_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::raw_material_split::tests::raw_material_split_recorded_issue_requires_unchanged_measurements`:3](../../../src/core/raw_material_split_tests.rs#L3) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-004](../rules/split.md#br-split-004) |
| [`core::raw_material_split::tests::raw_material_split_issues_record_exact_discrepancy_without_accepting_split`:34](../../../src/core/raw_material_split_tests.rs#L34) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-004](../rules/split.md#br-split-004) |
| [`core::raw_material_split::tests::raw_material_split_minimum_width_and_exact_cut_plan`:100](../../../src/core/raw_material_split_tests.rs#L100) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`core::raw_material_split::tests::raw_material_split_exact_balance`:127](../../../src/core/raw_material_split_tests.rs#L127) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`core::raw_material_split::tests::raw_material_split_rejects_invalid_sizes_and_quantities`:160](../../../src/core/raw_material_split_tests.rs#L160) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`core::raw_material_split::tests::raw_material_split_requires_positive_waste_even_with_balanced_net`:174](../../../src/core/raw_material_split_tests.rs#L174) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`core::raw_material_split::tests::raw_material_split_requires_measured_weights_and_explicit_waste`:188](../../../src/core/raw_material_split_tests.rs#L188) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`core::raw_material_split::tests::raw_material_split_name_uses_child_width_and_inherited_micron`:217](../../../src/core/raw_material_split_tests.rs#L217) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`core::raw_material_split::tests::raw_material_split_length_m_validation`:235](../../../src/core/raw_material_split_tests.rs#L235) | o‘tdi [E04](../test-runs.md#e04) | [BR-SPLIT-002](../rules/split.md#br-split-002) |

## TST-0073

[`src/core/returned_paint_inline_tests.rs`](../../../src/core/returned_paint_inline_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::returned_paint::tests::rasxot_and_astatka_stay_separate`:6](../../../src/core/returned_paint_inline_tests.rs#L6) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |
| [`core::returned_paint::tests::minimum_returned_paint_fields_are_checked_per_usage`:60](../../../src/core/returned_paint_inline_tests.rs#L60) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-001](../rules/paint.md#br-paint-001) |
| [`core::returned_paint::tests::calculates_color_mix_and_all_solvent_fields_as_pure_alcohol`:93](../../../src/core/returned_paint_inline_tests.rs#L93) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |
| [`core::returned_paint::tests::treats_named_values_inside_mix_item_as_mix`:129](../../../src/core/returned_paint_inline_tests.rs#L129) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |
| [`core::returned_paint::tests::rejects_astatka_that_would_make_a_final_value_negative`:158](../../../src/core/returned_paint_inline_tests.rs#L158) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |
| [`core::returned_paint::tests::keeps_eleven_digit_input_precision_without_floating_point_rounding`:187](../../../src/core/returned_paint_inline_tests.rs#L187) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |

## TST-0074

[`src/core/rezka/service_tests.rs`](../../../src/core/rezka/service_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::rezka::service::service_tests::split_keeps_scrap_in_repack_without_printing_qr`:83](../../../src/core/rezka/service_tests.rs#L83) | o‘tdi [E11](../test-runs.md#e11) | [BR-SPLIT-007](../rules/split.md#br-split-007) |
| [`core::rezka::service::service_tests::client_split_commits_only_after_prepared_epcs_are_confirmed`:244](../../../src/core/rezka/service_tests.rs#L244) | o‘tdi [E11](../test-runs.md#e11) | [BR-SPLIT-007](../rules/split.md#br-split-007) |
| [`core::rezka::service::service_tests::client_split_rejects_duplicate_prepared_epcs`:284](../../../src/core/rezka/service_tests.rs#L284) | o‘tdi [E11](../test-runs.md#e11) | [BR-SPLIT-007](../rules/split.md#br-split-007) |

## TST-0075

[`src/core/rps_batch/store_tests.rs`](../../../src/core/rps_batch/store_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::rps_batch::store::tests::lmdb_batch_store_completes_and_lists_history`:45](../../../src/core/rps_batch/store_tests.rs#L45) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-006](../rules/batch.md#br-batch-006) |
| [`core::rps_batch::store::tests::lmdb_batch_store_rejects_batch_code_reuse`:72](../../../src/core/rps_batch/store_tests.rs#L72) | o‘tdi [E06](../test-runs.md#e06) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |

## TST-0076

[`src/core/session/expiry_policy_tests.rs`](../../../src/core/session/expiry_policy_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::session::manager::expiry_policy_tests::exact_deadline_is_expired_and_optional_ttl_preserves_nonexpiring_sessions`:15](../../../src/core/session/expiry_policy_tests.rs#L15) | o‘tdi [E22](../test-runs.md#e22) | [BR-ACCESS-015](../rules/access.md#br-access-015) |
| [`core::session::manager::expiry_policy_tests::restored_sessions_without_expiry_are_removed_across_access_paths`:28](../../../src/core/session/expiry_policy_tests.rs#L28) | o‘tdi [E22](../test-runs.md#e22) | [BR-ACCESS-015](../rules/access.md#br-access-015) |
| [`core::session::manager::expiry_policy_tests::expiry_cleanup_preserves_a_newer_record_and_unrelated_json_sessions`:66](../../../src/core/session/expiry_policy_tests.rs#L66) | o‘tdi [E22](../test-runs.md#e22) | [BR-ACCESS-015](../rules/access.md#br-access-015) |

## TST-0077

[`src/core/session/revocation_tests.rs`](../../../src/core/session/revocation_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::session::manager::revocation_tests::in_flight_read_cannot_repopulate_cache_after_revocation`:63](../../../src/core/session/revocation_tests.rs#L63) | o‘tdi [E30](../test-runs.md#e30) | [BR-ACCESS-015](../rules/access.md#br-access-015) |

## TST-0078

[`src/core/session/store/json.rs`](../../../src/core/session/store/json.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::session::store::json::independent_json_writers_preserve_renewal_logout_and_unrelated_updates`:195](../../../src/core/session/store/json.rs#L195) | o‘tdi [E30](../test-runs.md#e30) | [BR-ACCESS-016](../rules/access.md#br-access-016) |

## TST-0079

[`src/core/session/store_tests.rs`](../../../src/core/session/store_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::session::store::tests::lmdb_updates_and_deletes_expiry_index_entries`:130](../../../src/core/session/store_tests.rs#L130) | o‘tdi [E30](../test-runs.md#e30) | [BR-ACCESS-015](../rules/access.md#br-access-015) |
| [`core::session::store::tests::lmdb_deletes_all_sessions_for_exact_principal`:159](../../../src/core/session/store_tests.rs#L159) | o‘tdi [E30](../test-runs.md#e30) | [BR-ACCESS-015](../rules/access.md#br-access-015) |

## TST-0080

[`src/core/system_users.rs`](../../../src/core/system_users.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::system_users::brigader_tests::brigader_gets_a_unique_native_identity_and_phone_conflicts_are_rejected`:306](../../../src/core/system_users.rs#L306) | o‘tdi [E18](../test-runs.md#e18) | [BR-ACCESS-009](../rules/access.md#br-access-009) |

## TST-0081

[`src/core/worker_groups/tests.rs`](../../../src/core/worker_groups/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::worker_groups::tests::worker_group_accepts_custom_codes_schedule_and_rejects_duplicate_workers`:17](../../../src/core/worker_groups/tests.rs#L17) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-006](../rules/machine.md#br-machine-006) |
| [`core::worker_groups::tests::worker_group_can_be_renamed_without_leaving_the_old_group`:137](../../../src/core/worker_groups/tests.rs#L137) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-006](../rules/machine.md#br-machine-006) |
| [`core::worker_groups::tests::concurrent_edits_of_different_groups_preserve_both_changes`:232](../../../src/core/worker_groups/tests.rs#L232) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-006](../rules/machine.md#br-machine-006) |
