# Testlar · 02

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-01.md) · [Keyingi](test-03.md)

## TST-0028

[`src/core/production_map/progress_session/laminatsiya_merge_tests.rs`](../../../src/core/production_map/progress_session/laminatsiya_merge_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_progress::laminatsiya_merge_tests::laminatsiya_merge_requires_matching_complete_kadr_metadata`:4](../../../src/core/production_map/progress_session/laminatsiya_merge_tests.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |

## TST-0029

[`src/core/production_map/progress_session/merge_lineage_payload_tests.rs`](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::types::progress::merge_lineage_payload_tests::lineage_round_trip_preserves_splice_order_and_active_roll_sources`:18](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L18) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::types::progress::merge_lineage_payload_tests::lineage_rejects_two_active_inputs_and_duplicate_roll_sources`:41](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L41) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |
| [`core::production_map::types::progress::merge_lineage_payload_tests::output_lineage_rejects_duplicate_sequences`:66](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L66) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |
| [`core::production_map::types::progress::merge_lineage_payload_tests::active_roll_sources_must_exist_in_lineage_and_include_current_input`:92](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L92) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |

## TST-0030

[`src/core/production_map/progress_session/rezka_output_kadr_count_tests.rs`](../../../src/core/production_map/progress_session/rezka_output_kadr_count_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_progress_support::rezka_output_kadr_count_tests::bobina_sale_applies_only_to_the_final_rezka_occurrence`:59](../../../src/core/production_map/progress_session/rezka_output_kadr_count_tests.rs#L59) | o‘tdi [E04](../test-runs.md#e04) | [BR-MACHINE-003](../rules/machine.md#br-machine-003) |

## TST-0031

[`src/core/production_map/progress_session/runs/tests.rs`](../../../src/core/production_map/progress_session/runs/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::memory_store::runs::tests::memory_store_persists_session_partial_roll_and_output_source_lineage`:18](../../../src/core/production_map/progress_session/runs/tests.rs#L18) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |

## TST-0032

[`src/core/production_map/progress_session/service_progress_correction.rs`](../../../src/core/production_map/progress_session/service_progress_correction.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_progress_correction::tests::correction_refreshes_rezka_measurements_without_replacing_slot_identity_or_waste`:257](../../../src/core/production_map/progress_session/service_progress_correction.rs#L257) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`core::production_map::service_progress_correction::tests::reference_ignores_peremotka_even_when_previously_saved`:324](../../../src/core/production_map/progress_session/service_progress_correction.rs#L324) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) |
| [`core::production_map::service_progress_correction::tests::correction_rejects_negative_nonfinite_and_nonpositive_physical_measurements`:345](../../../src/core/production_map/progress_session/service_progress_correction.rs#L345) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-003](../rules/qr.md#br-qr-003) |

## TST-0033

[`src/core/production_map/progress_session/service_progress_metrics.rs`](../../../src/core/production_map/progress_session/service_progress_metrics.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_progress_metrics::tests::rezka_output_rejects_bobina_above_effective_gross`:451](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L451) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |

## TST-0034

[`src/core/production_map/progress_session/stage_lifecycle_tests.rs`](../../../src/core/production_map/progress_session/stage_lifecycle_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::progress::closed_orders::stage_lifecycle_tests::alternatives_do_not_merge_repeated_rezka_occurrences`:124](../../../src/core/production_map/progress_session/stage_lifecycle_tests.rs#L124) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::progress::closed_orders::stage_lifecycle_tests::alternative_operation_cannot_be_inferred_from_apparatus_queue_states`:164](../../../src/core/production_map/progress_session/stage_lifecycle_tests.rs#L164) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |

## TST-0035

[`src/core/production_map/qolip/resume.rs`](../../../src/core/production_map/qolip/resume.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_qolip::resume_tests::unchanged_history_reuses_only_its_own_alternative`:106](../../../src/core/production_map/qolip/resume.rs#L106) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) |
| [`core::production_map::service_qolip::resume_tests::changed_members_metadata_or_set_require_fresh_confirmation`:119](../../../src/core/production_map/qolip/resume.rs#L119) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) |

## TST-0036

[`src/core/production_map/queue/apparatus_identity.rs`](../../../src/core/production_map/queue/apparatus_identity.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::queue_state::apparatus::tests::queue_identity_requires_canonical_ids`:41](../../../src/core/production_map/queue/apparatus_identity.rs#L41) | o‘tdi [E04](../test-runs.md#e04) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`core::production_map::queue_state::apparatus::tests::queue_identity_does_not_match_titles_or_instance_suffixes`:55](../../../src/core/production_map/queue/apparatus_identity.rs#L55) | o‘tdi [E04](../test-runs.md#e04) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`core::production_map::queue_state::apparatus::tests::storage_resolution_is_exact_and_fails_closed_for_legacy_keys`:72](../../../src/core/production_map/queue/apparatus_identity.rs#L72) | o‘tdi [E04](../test-runs.md#e04) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`core::production_map::queue_state::apparatus::tests::search_key_is_canonical_id_only`:81](../../../src/core/production_map/queue/apparatus_identity.rs#L81) | o‘tdi [E04](../test-runs.md#e04) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |

## TST-0037

[`src/core/production_map/queue/policy.rs`](../../../src/core/production_map/queue/policy.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::queue::policy::tests::requeued_pending_resume_is_explicit_exception`:191](../../../src/core/production_map/queue/policy.rs#L191) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |

## TST-0038

[`src/core/production_map/queue_state/tests.rs`](../../../src/core/production_map/queue_state/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::queue_state::tests::progress_output_actions_have_one_canonical_classification`:34](../../../src/core/production_map/queue_state/tests.rs#L34) | o‘tdi [E03](../test-runs.md#e03) | [BR-RUN-006](../rules/run.md#br-run-006) |
| [`core::production_map::queue_state::tests::first_actionable_skips_completed_orders`:59](../../../src/core/production_map/queue_state/tests.rs#L59) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::first_actionable_prioritizes_in_progress_order`:68](../../../src/core/production_map/queue_state/tests.rs#L68) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::print_preflight_is_a_persisted_active_state_without_starting_work`:75](../../../src/core/production_map/queue_state/tests.rs#L75) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-005](../rules/queue.md#br-queue-005) |
| [`core::production_map::queue_state::tests::paused_work_keeps_sequence_priority_without_occupying_the_apparatus`:94](../../../src/core/production_map/queue_state/tests.rs#L94) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::strict_queue_start_and_resume_follow_the_current_sequence`:104](../../../src/core/production_map/queue_state/tests.rs#L104) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::free_pick_resume_cannot_create_two_active_orders`:144](../../../src/core/production_map/queue_state/tests.rs#L144) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::effective_sequence_appends_unsequenced_orders_oldest_first`:158](../../../src/core/production_map/queue_state/tests.rs#L158) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) |
| [`core::production_map::queue_state::tests::effective_sequence_appends_new_orders_after_saved_sequence`:167](../../../src/core/production_map/queue_state/tests.rs#L167) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) |
| [`core::production_map::queue_state::tests::effective_sequence_skips_missing_orders`:185](../../../src/core/production_map/queue_state/tests.rs#L185) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) |
| [`core::production_map::queue_state::tests::effective_sequence_excludes_frozen_orders_without_readding_them`:196](../../../src/core/production_map/queue_state/tests.rs#L196) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) |
| [`core::production_map::queue_state::tests::start_and_complete_flow`:208](../../../src/core/production_map/queue_state/tests.rs#L208) | o‘tdi [E03](../test-runs.md#e03) | [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-007](../rules/run.md#br-run-007) |
| [`core::production_map::queue_state::tests::progress_actions_pause_resume_and_complete_active_order`:224](../../../src/core/production_map/queue_state/tests.rs#L224) | o‘tdi [E03](../test-runs.md#e03) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`core::production_map::queue_state::tests::merge_keeps_only_an_in_progress_order_in_progress`:243](../../../src/core/production_map/queue_state/tests.rs#L243) | o‘tdi [E03](../test-runs.md#e03) | [BR-RUN-005](../rules/run.md#br-run-005) |
| [`core::production_map::queue_state::tests::frozen_order_cannot_resume_until_admin_unfreezes_it`:255](../../../src/core/production_map/queue_state/tests.rs#L255) | o‘tdi [E03](../test-runs.md#e03) | [BR-RUN-004](../rules/run.md#br-run-004) |
| [`core::production_map::queue_state::tests::unordered_action_allows_any_pending_order`:276](../../../src/core/production_map/queue_state/tests.rs#L276) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::unordered_action_blocks_second_start_while_order_in_progress`:289](../../../src/core/production_map/queue_state/tests.rs#L289) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::unordered_action_allows_start_when_other_order_is_paused`:299](../../../src/core/production_map/queue_state/tests.rs#L299) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`core::production_map::queue_state::tests::apparatus_storage_key_requires_exact_canonical_id`:314](../../../src/core/production_map/queue_state/tests.rs#L314) | o‘tdi [E03](../test-runs.md#e03) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`core::production_map::queue_state::tests::apparatus_ids_match_requires_canonical_id`:326](../../../src/core/production_map/queue_state/tests.rs#L326) | o‘tdi [E03](../test-runs.md#e03) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`core::production_map::queue_state::tests::apparatus_search_key_accepts_canonical_id_only`:347](../../../src/core/production_map/queue_state/tests.rs#L347) | o‘tdi [E03](../test-runs.md#e03) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`core::production_map::queue_state::tests::effective_sequence_only_contains_visible_unique_ids`:357](../../../src/core/production_map/queue_state/tests.rs#L357) | o‘tdi [E03](../test-runs.md#e03) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) |

## TST-0039

[`src/core/production_map/sequence_move.rs`](../../../src/core/production_map/sequence_move.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::sequence_move::canonical_delta_tests::canonical_delta_when_clamped_by_active_order_never_violates_barrier`:382](../../../src/core/production_map/sequence_move.rs#L382) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) |

## TST-0040

[`src/core/production_map/service_mutation_guard_tests.rs`](../../../src/core/production_map/service_mutation_guard_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service::mutation_guard::tests::independent_apparatuses_overlap_even_when_using_the_same_group`:14](../../../src/core/production_map/service_mutation_guard_tests.rs#L14) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) · [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::service::mutation_guard::tests::same_apparatus_or_same_roll_cannot_overlap`:31](../../../src/core/production_map/service_mutation_guard_tests.rs#L31) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-WIP-001](../rules/wip.md#br-wip-001) |
| [`core::production_map::service::mutation_guard::tests::broad_mutations_exclude_every_scoped_action`:60](../../../src/core/production_map/service_mutation_guard_tests.rs#L60) | o‘tdi [E04](../test-runs.md#e04) | [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-MACHINE-002](../rules/machine.md#br-machine-002) · [BR-RUN-004](../rules/run.md#br-run-004) |
| [`core::production_map::service::mutation_guard::tests::opposite_resource_order_and_waiter_cancellation_do_not_split_locks`:86](../../../src/core/production_map/service_mutation_guard_tests.rs#L86) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |

## TST-0041

[`src/core/production_map/service_worker_snapshot_tests.rs`](../../../src/core/production_map/service_worker_snapshot_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service::worker_snapshot::tests::apparatus_controls_match_full_controls_with_scoped_material_and_opening_wip_reads`:242](../../../src/core/production_map/service_worker_snapshot_tests.rs#L242) | o‘tdi [E04](../test-runs.md#e04) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |

## TST-0042

[`src/core/production_map/stage_execution_tests.rs`](../../../src/core/production_map/stage_execution_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::stage_execution::tests::unused_candidates_are_not_required`:69](../../../src/core/production_map/stage_execution_tests.rs#L69) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::first_finisher_report_does_not_close_an_active_peer`:80](../../../src/core/production_map/stage_execution_tests.rs#L80) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::approved_zero_output_closes_only_its_execution_without_a_production_report`:92](../../../src/core/production_map/stage_execution_tests.rs#L92) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-006](../rules/close.md#br-close-006) |
| [`core::production_map::stage_execution::tests::late_upstream_closing_requests_only_missing_reports`:114](../../../src/core/production_map/stage_execution_tests.rs#L114) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::late_upstream_without_new_output_closes_already_reported_downstream`:135](../../../src/core/production_map/stage_execution_tests.rs#L135) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::waiting_or_in_use_input_prevents_whole_stage_completion`:151](../../../src/core/production_map/stage_execution_tests.rs#L151) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::unclaimed_input_defers_notification_but_not_manual_accounting`:165](../../../src/core/production_map/stage_execution_tests.rs#L165) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::new_work_invalidates_older_report_but_does_not_erase_it`:188](../../../src/core/production_map/stage_execution_tests.rs#L188) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::local_completion_ignores_active_peer_and_open_upstream_but_not_available_input`:208](../../../src/core/production_map/stage_execution_tests.rs#L208) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::local_completion_requires_own_finished_execution_and_its_accepted_report`:228](../../../src/core/production_map/stage_execution_tests.rs#L228) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::retry_does_not_steal_last_report_position`:243](../../../src/core/production_map/stage_execution_tests.rs#L243) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |
| [`core::production_map::stage_execution::tests::audit_during_active_work_does_not_finish_it`:259](../../../src/core/production_map/stage_execution_tests.rs#L259) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |

## TST-0043

[`src/core/production_map/store_port_tests.rs`](../../../src/core/production_map/store_port_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::store_port::tests::snapshot_logs_preserve_latest_stage_states_and_freezes_in_tie_order`:6](../../../src/core/production_map/store_port_tests.rs#L6) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-012](../rules/history.md#br-history-012) |

## TST-0044

[`src/core/production_map/tests/audit.rs`](../../../src/core/production_map/tests/audit.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::audit::production_workflow_audit_reports_duplicate_qr_and_unknown_order_batch`:13](../../../src/core/production_map/tests/audit.rs#L13) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-004](../rules/history.md#br-history-004) |

## TST-0045

[`src/core/production_map/tests/brigader.rs`](../../../src/core/production_map/tests/brigader.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::brigader::brigader_can_unlock_another_workers_paddon_without_free_movement`:56](../../../src/core/production_map/tests/brigader.rs#L56) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) |

## TST-0046

[`src/core/production_map/tests/compile_run.rs`](../../../src/core/production_map/tests/compile_run.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::compile_run::compile_map_rejects_cycles`:98](../../../src/core/production_map/tests/compile_run.rs#L98) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-009](../rules/map.md#br-map-009) |
| [`core::production_map::tests::compile_run::compile_map_validates_dynamic_rezka_frame_groups`:126](../../../src/core/production_map/tests/compile_run.rs#L126) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-009](../rules/map.md#br-map-009) |
| [`core::production_map::tests::compile_run::run_map_evaluates_formulas_and_generates_task_drafts`:159](../../../src/core/production_map/tests/compile_run.rs#L159) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-009](../rules/map.md#br-map-009) |
| [`core::production_map::tests::compile_run::run_map_stops_at_condition_when_runtime_variable_is_missing`:217](../../../src/core/production_map/tests/compile_run.rs#L217) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-009](../rules/map.md#br-map-009) |
| [`core::production_map::tests::compile_run::run_map_rejects_non_positive_node_qty`:234](../../../src/core/production_map/tests/compile_run.rs#L234) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-009](../rules/map.md#br-map-009) |

## TST-0047

[`src/core/production_map/tests/cooperative_visibility.rs`](../../../src/core/production_map/tests/cooperative_visibility.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::cooperative_visibility::local_report_on_repeated_machine_uses_latest_occurrence_without_closing_upstream`:89](../../../src/core/production_map/tests/cooperative_visibility.rs#L89) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-012](../rules/map.md#br-map-012) |

## TST-0048

[`src/core/production_map/tests/map_edit.rs`](../../../src/core/production_map/tests/map_edit.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::map_edit::legacy_map_save_preserves_bobina_sale_setting`:23](../../../src/core/production_map/tests/map_edit.rs#L23) | o‘tdi [E04](../test-runs.md#e04) | [BR-MACHINE-003](../rules/machine.md#br-machine-003) |
| [`core::production_map::tests::map_edit::started_stage_is_immutable_but_future_stage_can_be_replaced`:75](../../../src/core/production_map/tests/map_edit.rs#L75) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-001](../rules/map.md#br-map-001) |
| [`core::production_map::tests::map_edit::map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback`:140](../../../src/core/production_map/tests/map_edit.rs#L140) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-001](../rules/map.md#br-map-001) |
| [`core::production_map::tests::map_edit::completed_session_locks_stage_even_without_queue_state`:192](../../../src/core/production_map/tests/map_edit.rs#L192) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-001](../rules/map.md#br-map-001) |

## TST-0049

[`src/core/production_map/tests/material_assignment_alternatives.rs`](../../../src/core/production_map/tests/material_assignment_alternatives.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::material_assignment_alternatives::raw_material_assignment_candidate_options_reuse_the_supplied_map_snapshot`:113](../../../src/core/production_map/tests/material_assignment_alternatives.rs#L113) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |

## TST-0050

[`src/core/production_map/tests/opening_wip.rs`](../../../src/core/production_map/tests/opening_wip.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::opening_wip::strict_queue_rejects_opening_wip_outside_sequence_head`:126](../../../src/core/production_map/tests/opening_wip.rs#L126) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |
| [`core::production_map::tests::opening_wip::opening_wip_creates_unique_batches_and_replays_idempotently`:210](../../../src/core/production_map/tests/opening_wip.rs#L210) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_requires_roll_passport_metrics_for_entry_operation`:262](../../../src/core/production_map/tests/opening_wip.rs#L262) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_location_must_be_a_real_apparatus_in_the_order_map`:297](../../../src/core/production_map/tests/opening_wip.rs#L297) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_rejects_non_entry_apparatus_and_started_order`:404](../../../src/core/production_map/tests/opening_wip.rs#L404) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_idempotency_conflict_fails_closed`:439](../../../src/core/production_map/tests/opening_wip.rs#L439) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_from_source_stage_is_scannable_only_at_the_next_stage`:464](../../../src/core/production_map/tests/opening_wip.rs#L464) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |
| [`core::production_map::tests::opening_wip::opening_wip_source_allows_each_legal_next_stage_alternative`:620](../../../src/core/production_map/tests/opening_wip.rs#L620) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_source_can_be_reused_after_its_target_stage_is_completed`:698](../../../src/core/production_map/tests/opening_wip.rs#L698) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`core::production_map::tests::opening_wip::opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake`:829](../../../src/core/production_map/tests/opening_wip.rs#L829) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-004](../rules/wip.md#br-wip-004) |
| [`core::production_map::tests::opening_wip::opening_wip_delete_rejects_non_admin_and_used_batch`:868](../../../src/core/production_map/tests/opening_wip.rs#L868) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-004](../rules/wip.md#br-wip-004) |
| [`core::production_map::tests::opening_wip::mixed_opening_and_production_wip_accept_either_without_consuming_the_other`:941](../../../src/core/production_map/tests/opening_wip.rs#L941) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |
| [`core::production_map::tests::opening_wip::opening_wip_merge_control_requires_another_waiting_roll`:1058](../../../src/core/production_map/tests/opening_wip.rs#L1058) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |
| [`core::production_map::tests::opening_wip::hidden_completed_order_with_opening_wip_keeps_strict_queue_priority`:1110](../../../src/core/production_map/tests/opening_wip.rs#L1110) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |

## TST-0051

[`src/core/production_map/tests/order_control.rs`](../../../src/core/production_map/tests/order_control.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::order_control::early_close_unstarted_order_is_immediate_archived_and_not_deletable`:13](../../../src/core/production_map/tests/order_control.rs#L13) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-005](../rules/map.md#br-map-005) |
| [`core::production_map::tests::order_control::early_close_waits_for_last_roll_and_preserves_history_and_output`:64](../../../src/core/production_map/tests/order_control.rs#L64) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-005](../rules/map.md#br-map-005) |
| [`core::production_map::tests::order_control::early_close_frozen_and_paused_orders_preserves_original_events`:114](../../../src/core/production_map/tests/order_control.rs#L114) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-005](../rules/map.md#br-map-005) |
| [`core::production_map::tests::order_control::early_close_upgrades_pending_freeze_and_requires_comment`:136](../../../src/core/production_map/tests/order_control.rs#L136) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-005](../rules/map.md#br-map-005) |
| [`core::production_map::tests::order_control::freeze_request_requires_worker_pause_then_blocks_worker_actions`:233](../../../src/core/production_map/tests/order_control.rs#L233) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`core::production_map::tests::order_control::assigned_replacement_worker_can_freeze_without_taking_work_ownership`:431](../../../src/core/production_map/tests/order_control.rs#L431) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-004](../rules/run.md#br-run-004) |
| [`core::production_map::tests::order_control::freeze_request_issue_safe_stop_rejects_partial_output_without_mutation`:512](../../../src/core/production_map/tests/order_control.rs#L512) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`core::production_map::tests::order_control::freeze_request_rejects_an_order_frozen_on_another_apparatus`:613](../../../src/core/production_map/tests/order_control.rs#L613) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`core::production_map::tests::order_control::worker_issue_freezes_bosma_without_completion_metrics_and_unfreeze_restores_validation`:657](../../../src/core/production_map/tests/order_control.rs#L657) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-004](../rules/run.md#br-run-004) |
| [`core::production_map::tests::order_control::closed_order_logs_include_freeze_lifecycle_events`:892](../../../src/core/production_map/tests/order_control.rs#L892) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-004](../rules/history.md#br-history-004) |
| [`core::production_map::tests::order_control::cancelled_freeze_request_rejects_a_late_card_pause`:984](../../../src/core/production_map/tests/order_control.rs#L984) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |
| [`core::production_map::tests::order_control::already_paused_order_leaves_queue_and_unfreeze_appends_at_tail`:1061](../../../src/core/production_map/tests/order_control.rs#L1061) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |
| [`core::production_map::tests::order_control::unfreeze_recovers_control_only_refreeze_after_order_was_requeued`:1245](../../../src/core/production_map/tests/order_control.rs#L1245) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |
| [`core::production_map::tests::order_control::roll_detached_order_can_freeze_unfreeze_and_refreeze`:1356](../../../src/core/production_map/tests/order_control.rs#L1356) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`core::production_map::tests::order_control::freeze_and_unfreeze_only_update_target_apparatus_and_append_tail`:1445](../../../src/core/production_map/tests/order_control.rs#L1445) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |
| [`core::production_map::tests::order_control::delete_uses_current_three_conditions_and_returns_all_blockers`:1547](../../../src/core/production_map/tests/order_control.rs#L1547) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_ignores_downstream_alternative_queue_heads`:1752](../../../src/core/production_map/tests/order_control.rs#L1752) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_blocks_initial_queue_head_even_without_started_work`:1775](../../../src/core/production_map/tests/order_control.rs#L1775) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_checks_every_candidate_of_the_initial_alternative_stage`:1796](../../../src/core/production_map/tests/order_control.rs#L1796) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_retains_raw_material_block_and_never_unlinks_automatically`:1865](../../../src/core/production_map/tests/order_control.rs#L1865) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_retains_work_history_block_on_downstream_apparatus`:1898](../../../src/core/production_map/tests/order_control.rs#L1898) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_keeps_unknown_historical_apparatus_block_without_exposing_id`:1924](../../../src/core/production_map/tests/order_control.rs#L1924) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::delete_blocks_opening_wip_without_work_or_material`:1948](../../../src/core/production_map/tests/order_control.rs#L1948) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-017](../rules/map.md#br-map-017) |
| [`core::production_map::tests::order_control::fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition`:1994](../../../src/core/production_map/tests/order_control.rs#L1994) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) |
| [`core::production_map::tests::order_control::global_freeze_stops_mixed_production_and_colour_trials`:2256](../../../src/core/production_map/tests/order_control.rs#L2256) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`core::production_map::tests::order_control::global_freeze_of_unstarted_order_never_creates_production_work`:2321](../../../src/core/production_map/tests/order_control.rs#L2321) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`core::production_map::tests::order_control::legacy_queue_only_unfreeze_has_no_fictional_worker_recipient`:2336](../../../src/core/production_map/tests/order_control.rs#L2336) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |

## TST-0052

[`src/core/production_map/tests/pending_move.rs`](../../../src/core/production_map/tests/pending_move.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::pending_move::pending_move_persists_tail_after_all_existing_target_orders`:159](../../../src/core/production_map/tests/pending_move.rs#L159) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |
| [`core::production_map::tests::pending_move::pending_move_preserves_own_preflight_and_batch_atomicity`:173](../../../src/core/production_map/tests/pending_move.rs#L173) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |
| [`core::production_map::tests::pending_move::pending_move_rejects_live_session_even_if_queue_row_is_missing`:227](../../../src/core/production_map/tests/pending_move.rs#L227) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |
| [`core::production_map::tests::pending_move::pending_move_rejects_stale_queue_without_changing_maps_or_sequences`:256](../../../src/core/production_map/tests/pending_move.rs#L256) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |

## TST-0053

[`src/core/production_map/tests/print_preflight.rs`](../../../src/core/production_map/tests/print_preflight.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::print_preflight::order_edit_preflight_allows_layout_changes_until_actual_start`:20](../../../src/core/production_map/tests/print_preflight.rs#L20) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-002](../rules/map.md#br-map-002) · [BR-RUN-003](../rules/run.md#br-run-003) |
| [`core::production_map::tests::print_preflight::reopen_colour_rejects_started_work_and_stale_persistence_requests`:107](../../../src/core/production_map/tests/print_preflight.rs#L107) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-003](../rules/run.md#br-run-003) |
| [`core::production_map::tests::print_preflight::passed_colour_freeze_keeps_detail_controls_without_starting_production`:138](../../../src/core/production_map/tests/print_preflight.rs#L138) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-003](../rules/run.md#br-run-003) |
| [`core::production_map::tests::print_preflight::another_orders_preflight_blocks_start_with_a_distinct_reason`:313](../../../src/core/production_map/tests/print_preflight.rs#L313) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-002](../rules/run.md#br-run-002) |
| [`core::production_map::tests::print_preflight::color_button_starts_preflight_and_locks_order_operations`:386](../../../src/core/production_map/tests/print_preflight.rs#L386) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-002](../rules/run.md#br-run-002) |

## TST-0054

[`src/core/production_map/tests/printing_transfer.rs`](../../../src/core/production_map/tests/printing_transfer.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_accepts_detached_rolls_and_preserves_all_output_history`:57](../../../src/core/production_map/tests/printing_transfer.rs#L57) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_resumes_temporary_pause_without_synthetic_output`:141](../../../src/core/production_map/tests/printing_transfer.rs#L141) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_can_fail_over_again_and_replay_without_changing_newer_work`:203](../../../src/core/production_map/tests/printing_transfer.rs#L203) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_leaves_downstream_waiting_in_use_and_processed_rolls_untouched`:241](../../../src/core/production_map/tests/printing_transfer.rs#L241) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_selects_existing_alternative_and_preserves_other_occurrences`:311](../../../src/core/production_map/tests/printing_transfer.rs#L311) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_moves_only_its_mounted_input_ownership`:368](../../../src/core/production_map/tests/printing_transfer.rs#L368) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_revalidates_target_tooling_and_required_materials_before_resume`:437](../../../src/core/production_map/tests/printing_transfer.rs#L437) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_stays_paused_when_target_is_busy_and_preserves_its_queue`:590](../../../src/core/production_map/tests/printing_transfer.rs#L590) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`core::production_map::tests::service_flow::printing_transfer::printing_transfer_preserves_opening_wip_intake_and_moves_its_mounted_owner`:640](../../../src/core/production_map/tests/printing_transfer.rs#L640) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |
