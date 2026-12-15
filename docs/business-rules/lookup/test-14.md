# Testlar · 14

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-13.md) · [Keyingi](test-15.md)

## TST-0352

[`test/werka_paddon_api_test.dart`](../../../../accord_mobile_v2/test/werka_paddon_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`single WIP stale token returns conflict without automatic POST retry`:141](../../../../accord_mobile_v2/test/werka_paddon_api_test.dart#L141) | o‘tdi [V03](../test-runs.md#v03) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) |

## TST-0353

[`test/werka_paddon_receive_test.dart`](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preview shows all rolls; confirm receives whole pallet once`:379](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart#L379) | o‘tdi [V03](../test-runs.md#v03) | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) |
| [`uncertain write forces reload and does not repeat receipt`:445](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart#L445) | o‘tdi [V03](../test-runs.md#v03) | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) |

## TST-0354

[`test/wip_qr_reprint_test.dart`](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`missing printer fails before requesting a print`:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) | o‘tdi [V01](../test-runs.md#v01) | [BR-QR-004](../rules/qr.md#br-qr-004) |
| [`a network reprint submits one copy with the original QR and batch`:49](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L49) | o‘tdi [V01](../test-runs.md#v01) | [BR-QR-004](../rules/qr.md#br-qr-004) |
| [`server failures keep their status and local printing requires a job`:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73) | o‘tdi [V01](../test-runs.md#v01) | [BR-QR-004](../rules/qr.md#br-qr-004) |

## TST-0355

[`test/work_reactivation_api_test.dart`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`reactivation retains exact preview identity and token: $batchId`:52](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L52) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`reactivation denial cannot yield executable target: $reason`:94](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L94) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`reactivation target is bound to preview account`:127](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L127) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-002](../rules/close.md#br-close-002) |
| [`reactivation discards preview received after an account switch`:141](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L141) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-002](../rules/close.md#br-close-002) |
| [`reactivation write failure is not replayed: $status`:157](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L157) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-002](../rules/close.md#br-close-002) |
| [`reactivation rejects training and test mode without requests`:176](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L176) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-002](../rules/close.md#br-close-002) |

## TST-0356

[`test/work_reactivation_reclose_api_test.dart`](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`reclose accepts the Rezka master who owns the continuation`:63](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart#L63) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`lost reclose response is not replayed`:147](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart#L147) | o‘tdi [V01](../test-runs.md#v01) | [BR-CLOSE-004](../rules/close.md#br-close-004) |

## TST-0357

[`test/worker_daily_waste_screen_test.dart`](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`daily waste for ${role.name}`:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22) | o‘tdi [V02](../test-runs.md#v02) | [BR-ACCESS-005](../rules/access.md#br-access-005) · [BR-WASTE-001](../rules/waste.md#br-waste-001) |

## TST-0358

[`test/worker_list_api_test.dart`](../../../../accord_mobile_v2/test/worker_list_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`temporary pause display survives cache and live resume without authority`:237](../../../../accord_mobile_v2/test/worker_list_api_test.dart#L237) | o‘tdi [V12](../test-runs.md#v12) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |
| [`compact list rejects malformed rows, authority and incomplete states`:265](../../../../accord_mobile_v2/test/worker_list_api_test.dart#L265) | o‘tdi [V12](../test-runs.md#v12) | [BR-SYNC-011](../rules/sync.md#br-sync-011) |

## TST-0359

[`test/worker_material_use_panel_test.dart`](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`no button without eligible material, permission=$enabled`:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50) | o‘tdi [V02](../test-runs.md#v02) | [BR-MATERIAL-007](../rules/material.md#br-material-007) |
| [`precomputed material scan: $scenario`:71](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L71) | o‘tdi [V02](../test-runs.md#v02) | [BR-MATERIAL-007](../rules/material.md#br-material-007) |

## TST-0360

[`test/worker_queue_warm_page_test.dart`](../../../../accord_mobile_v2/test/worker_queue_warm_page_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`persisted rows beat an unfinished warm read and cannot be overwritten by it`:153](../../../../accord_mobile_v2/test/worker_queue_warm_page_test.dart#L153) | o‘tdi [V05](../test-runs.md#v05) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |

## TST-0361

[`test/worker_queue_warm_store_test.dart`](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`a real delta gap causes one canonical reconciliation`:267](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart#L267) | o‘tdi [V03](../test-runs.md#v03) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |
| [`permission loss clears rows and prevents socket reconnect`:412](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart#L412) | o‘tdi [V03](../test-runs.md#v03) | [BR-SYNC-004](../rules/sync.md#br-sync-004) |

## TST-0362

[`test/worker_queue_window_api_test.dart`](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`REST and websocket carry the same search window with limit $limit`:42](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart#L42) | o‘tdi [V01](../test-runs.md#v01) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |
| [`a delta from a previous limit cannot mutate the new window`:137](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart#L137) | o‘tdi [V01](../test-runs.md#v01) | [BR-SYNC-001](../rules/sync.md#br-sync-001) |

## TST-0363

[`tests/active_paddon_snapshot_cache.rs`](../../../tests/active_paddon_snapshot_cache.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`selection_set_change_repeat_clear_leave_shared_snapshot_untouched`:257](../../../tests/active_paddon_snapshot_cache.rs#L257) | o‘tdi [E08](../test-runs.md#e08) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |
| [`selection_is_scoped_by_actor_role_reference_and_apparatus`:314](../../../tests/active_paddon_snapshot_cache.rs#L314) | o‘tdi [E08](../test-runs.md#e08) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |

## TST-0364

[`tests/cancel_start.rs`](../../../tests/cancel_start.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely`:232](../../../tests/cancel_start.rs#L232) | ignore, ishlatilmadi | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |
| [`later_work_stale_resources_and_missing_checkpoints_cannot_be_undone`:310](../../../tests/cancel_start.rs#L310) | ignore, ishlatilmadi | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |

## TST-0365

[`tests/cancel_start/http.rs`](../../../tests/cancel_start/http.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`endpoint_requires_worker_authority_and_rejects_client_metrics`:16](../../../tests/cancel_start/http.rs#L16) | ignore, ishlatilmadi | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |

## TST-0366

[`tests/cancel_start/resources.rs`](../../../tests/cancel_start/resources.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`raw_material_claims_restore_atomically_and_repeat_usage_is_audited`:99](../../../tests/cancel_start/resources.rs#L99) | ignore, ishlatilmadi | [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) |
| [`opening_wip_keeps_its_original_label_quantity_and_history`:186](../../../tests/cancel_start/resources.rs#L186) | ignore, ishlatilmadi | [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) |

## TST-0367

[`tests/cancel_start/scanned_wip.rs`](../../../tests/cancel_start/scanned_wip.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`scanned_wip_opening_input_returns_original_qr_quantity_and_intake`:5](../../../tests/cancel_start/scanned_wip.rs#L5) | ignore, ishlatilmadi | [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) |
| [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor`:54](../../../tests/cancel_start/scanned_wip.rs#L54) | ignore, ishlatilmadi | [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) |
| [`rezka_settings_changes_allow_both_unused_start_rollbacks`:96](../../../tests/cancel_start/scanned_wip.rs#L96) | ignore, ishlatilmadi | [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) · [BR-MACHINE-003](../rules/machine.md#br-machine-003) |
| [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input`:184](../../../tests/cancel_start/scanned_wip.rs#L184) | ignore, ishlatilmadi | [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) |
| [`scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes`:268](../../../tests/cancel_start/scanned_wip.rs#L268) | ignore, ishlatilmadi | [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) |
| [`scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output`:316](../../../tests/cancel_start/scanned_wip.rs#L316) | ignore, ishlatilmadi | [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) |
| [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs`:362](../../../tests/cancel_start/scanned_wip.rs#L362) | ignore, ishlatilmadi | [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) |

## TST-0368

[`tests/lamination_layer_remainder.rs`](../../../tests/lamination_layer_remainder.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock`:56](../../../tests/lamination_layer_remainder.rs#L56) | ignore, ishlatilmadi | [BR-CALC-001](../rules/calc.md#br-calc-001) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-WIP-006](../rules/wip.md#br-wip-006) |

## TST-0369

[`tests/lamination_opening_wip_remainder.rs`](../../../tests/lamination_opening_wip_remainder.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`opening_remainders_keep_their_passport_and_scan_as_opening_wip`:25](../../../tests/lamination_opening_wip_remainder.rs#L25) | ignore, ishlatilmadi | [BR-HISTORY-011](../rules/history.md#br-history-011) |

## TST-0370

[`tests/lamination_settings.rs`](../../../tests/lamination_settings.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`only_managers_change_independent_labels_while_reporting_stays_available`:96](../../../tests/lamination_settings.rs#L96) | o‘tdi [E05](../test-runs.md#e05) | [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-MACHINE-005](../rules/machine.md#br-machine-005) |

## TST-0371

[`tests/layer_remainder_http.rs`](../../../tests/layer_remainder_http.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`offline_raw_reprint_preserves_original_producer_tare_and_dimensions`:145](../../../tests/layer_remainder_http.rs#L145) | o‘tdi [E05](../test-runs.md#e05) | [BR-WIP-006](../rules/wip.md#br-wip-006) |

## TST-0372

[`tests/layer_remainder_wip.rs`](../../../tests/layer_remainder_wip.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`remainder_keeps_lamination_open_without_counting_another_printed_roll`:148](../../../tests/layer_remainder_wip.rs#L148) | o‘tdi [E01](../test-runs.md#e01) | [BR-WIP-006](../rules/wip.md#br-wip-006) |
| [`waiting_remainder_keeps_roll_completion_partial_until_last_input`:211](../../../tests/layer_remainder_wip.rs#L211) | o‘tdi [E01](../test-runs.md#e01) | [BR-RUN-007](../rules/run.md#br-run-007) |
| [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source`:320](../../../tests/layer_remainder_wip.rs#L320) | o‘tdi [E01](../test-runs.md#e01) | [BR-WIP-006](../rules/wip.md#br-wip-006) |

## TST-0373

[`tests/metalayzer.rs`](../../../tests/metalayzer.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`marked_material_list_is_scoped_paginated_and_includes_consumed_stock`:203](../../../tests/metalayzer.rs#L203) | o‘tdi [E05](../test-runs.md#e05) | [BR-METAL-003](../rules/metal.md#br-metal-003) |
| [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock`:274](../../../tests/metalayzer.rs#L274) | o‘tdi [E05](../test-runs.md#e05) | [BR-METAL-001](../rules/metal.md#br-metal-001) · [BR-METAL-002](../rules/metal.md#br-metal-002) |
| [`postgres_mark_is_atomic_scoped_idempotent_and_retains_other_fields`:386](../../../tests/metalayzer.rs#L386) | ignored [E05](../test-runs.md#e05) | [BR-METAL-002](../rules/metal.md#br-metal-002) |

## TST-0374

[`tests/metalayzer_role.rs`](../../../tests/metalayzer_role.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`metalayzer_accounts_use_the_existing_provisioning_and_login_with_only_their_capability`:89](../../../tests/metalayzer_role.rs#L89) | o‘tdi [E01](../test-runs.md#e01) | [BR-ACCESS-009](../rules/access.md#br-access-009) · [BR-METAL-001](../rules/metal.md#br-metal-001) |
| [`custom_roles_cannot_give_metalayzer_stock_or_admin_powers`:133](../../../tests/metalayzer_role.rs#L133) | o‘tdi [E01](../test-runs.md#e01) | [BR-ACCESS-001](../rules/access.md#br-access-001) |
| [`waste_receiver_is_a_native_system_account_with_only_waste_access`:206](../../../tests/metalayzer_role.rs#L206) | o‘tdi [E01](../test-runs.md#e01) | [BR-ACCESS-009](../rules/access.md#br-access-009) |
| [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus`:280](../../../tests/metalayzer_role.rs#L280) | o‘tdi [E01](../test-runs.md#e01) | [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-003](../rules/waste.md#br-waste-003) |

## TST-0375

[`tests/order_reset_e2e.rs`](../../../tests/order_reset_e2e.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`order_reset_restores_a_real_database_to_the_pre_order_snapshot`:41](../../../tests/order_reset_e2e.rs#L41) | DB bajarilmadi | [BR-MAP-013](../rules/map.md#br-map-013) |

## TST-0376

[`tests/order_scan_bootstrap.rs`](../../../tests/order_scan_bootstrap.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`bootstrap_matches_three_legacy_requests_and_reports_cold_warm_bytes_without_writes`:604](../../../tests/order_scan_bootstrap.rs#L604) | o‘tdi [E01](../test-runs.md#e01) | [BR-QR-005](../rules/qr.md#br-qr-005) |
| [`oversized_section_is_bounded_and_preserves_the_control_and_other_section`:1302](../../../tests/order_scan_bootstrap.rs#L1302) | o‘tdi [E01](../test-runs.md#e01) | [BR-QR-005](../rules/qr.md#br-qr-005) |
| [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write`:1382](../../../tests/order_scan_bootstrap.rs#L1382) | o‘tdi [E01](../test-runs.md#e01) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`queue_action_optional_control_timeout_preserves_the_committed_ack`:1424](../../../tests/order_scan_bootstrap.rs#L1424) | o‘tdi [E01](../test-runs.md#e01) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`queue_action_legacy_ack_skips_optional_control_reads`:1448](../../../tests/order_scan_bootstrap.rs#L1448) | o‘tdi [E01](../test-runs.md#e01) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`queue_action_control_reauth_drops_presentation_after_assignment_change`:1462](../../../tests/order_scan_bootstrap.rs#L1462) | o‘tdi [E01](../test-runs.md#e01) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |
| [`prepare_discards_validation_when_target_freezes_during_the_read`:1776](../../../tests/order_scan_bootstrap.rs#L1776) | o‘tdi [E01](../test-runs.md#e01) | [BR-QR-005](../rules/qr.md#br-qr-005) |
| [`prepare_extra_sections_run_in_parallel_and_reauthenticate_after_reads`:1975](../../../tests/order_scan_bootstrap.rs#L1975) | o‘tdi [E01](../test-runs.md#e01) | [BR-QR-005](../rules/qr.md#br-qr-005) |
| [`prepare_extra_sections_retry_after_wip_changes_during_read`:1996](../../../tests/order_scan_bootstrap.rs#L1996) | o‘tdi [E01](../test-runs.md#e01) | [BR-QR-005](../rules/qr.md#br-qr-005) |

## TST-0377

[`tests/preparation_formula_orders.rs`](../../../tests/preparation_formula_orders.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`formula_orders_scope_edit_delete_and_shared_product`:52](../../../tests/preparation_formula_orders.rs#L52) | E0063 [E12](../test-runs.md#e12) | [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-002](../rules/formula.md#br-formula-002) |

## TST-0378

[`tests/preparation_formula_sets.rs`](../../../tests/preparation_formula_sets.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`formula_sets_backfill_identity_names_scopes_and_concurrent_creation`:47](../../../tests/preparation_formula_sets.rs#L47) | E0063 [E12](../test-runs.md#e12) | [BR-FORMULA-003](../rules/formula.md#br-formula-003) |
