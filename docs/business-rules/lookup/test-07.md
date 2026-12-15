# Testlar · 07

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-06.md) · [Keyingi](test-08.md)

## TST-0163

[`src/http/admin_route_tests/qolip_checkout.rs`](../../../src/http/admin_route_tests/qolip_checkout.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_checkout::qolip_checkout_decrements_location_and_rejects_overdraw`:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) |
| [`http::admin_route_tests::qolip_checkout::bosma_queue_start_requires_qolip_scan_even_without_product_spec`:114](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`http::admin_route_tests::qolip_checkout::pechat_queue_start_requires_matching_qolip_code_scan`:185](../../../src/http/admin_route_tests/qolip_checkout.rs#L185) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`http::admin_route_tests::qolip_checkout::catalog_qolip_starts_without_checkout_and_is_locked_by_active_order`:508](../../../src/http/admin_route_tests/qolip_checkout.rs#L508) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`http::admin_route_tests::qolip_checkout::failed_queue_commit_does_not_checkout_qolip`:715](../../../src/http/admin_route_tests/qolip_checkout.rs#L715) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |
| [`http::admin_route_tests::qolip_checkout::qolip_checkout_uses_authorized_location_snapshot`:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) |

## TST-0164

[`src/http/admin_route_tests/qolip_paddon_access.rs`](../../../src/http/admin_route_tests/qolip_paddon_access.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_paddon_access::qolip_paddon_and_archive_routes_require_authentication`:16](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L16) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`http::admin_route_tests::qolip_paddon_access::qolip_paddon_and_archive_routes_deny_unrelated_roles`:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`http::admin_route_tests::qolip_paddon_access::qolip_paddon_and_archive_routes_reject_wrong_methods_and_malformed_json`:48](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L48) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |

## TST-0165

[`src/http/admin_route_tests/qolip_product_transfer.rs`](../../../src/http/admin_route_tests/qolip_product_transfer.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_product_transfer::qolip_product_transfer_requires_qolipchi_even_for_admin`:9](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) |
| [`http::admin_route_tests::qolip_product_transfer::qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres`:27](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27) | ignored [E11](../test-runs.md#e11) | [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) |

## TST-0166

[`src/http/admin_route_tests/qolip_products_cache.rs`](../../../src/http/admin_route_tests/qolip_products_cache.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_products_cache::qolip_catalog_revalidates_data_and_authorization_before_304`:5](../../../src/http/admin_route_tests/qolip_products_cache.rs#L5) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) |

## TST-0167

[`src/http/admin_route_tests/qolip_return_move.rs`](../../../src/http/admin_route_tests/qolip_return_move.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_return_move::qolip_return_restores_stock_and_move_changes_cell`:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) |
| [`http::admin_route_tests::qolip_return_move::qolip_move_changes_only_the_location_across_existing_blocks`:125](../../../src/http/admin_route_tests/qolip_return_move.rs#L125) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) |
| [`http::admin_route_tests::qolip_return_move::qolip_return_can_restore_to_selected_cell`:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) |
| [`http::admin_route_tests::qolip_return_move::qolip_batch_move_moves_all_selected_locations_to_one_cell_atomically`:308](../../../src/http/admin_route_tests/qolip_return_move.rs#L308) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) |

## TST-0168

[`src/http/admin_route_tests/qolip_reworks.rs`](../../../src/http/admin_route_tests/qolip_reworks.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_reworks::qolip_rework_blocks_requirements_for_every_order_until_all_codes_return`:50](../../../src/http/admin_route_tests/qolip_reworks.rs#L50) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) |

## TST-0169

[`src/http/admin_route_tests/qolip_set_names.rs`](../../../src/http/admin_route_tests/qolip_set_names.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_set_names::qolip_set_names_persist_and_enforce_unique_names_and_access`:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) |

## TST-0170

[`src/http/admin_route_tests/queue_history.rs`](../../../src/http/admin_route_tests/queue_history.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_history::early_close_unstarted_order_route_retains_history_and_rejects_delete`:4](../../../src/http/admin_route_tests/queue_history.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-017](../rules/map.md#br-map-017) |
| [`http::admin_route_tests::queue_history::worker_completed_orders_are_apparatus_scoped_and_latest_first`:54](../../../src/http/admin_route_tests/queue_history.rs#L54) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-012](../rules/history.md#br-history-012) |
| [`http::admin_route_tests::queue_history::closed_orders_return_only_fully_completed_maps_with_action_logs`:250](../../../src/http/admin_route_tests/queue_history.rs#L250) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-012](../rules/history.md#br-history-012) |

## TST-0171

[`src/http/admin_route_tests/queue_progress/basic.rs`](../../../src/http/admin_route_tests/queue_progress/basic.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::basic::queue_pause_prints_progress_qr_and_resume_uses_lookup`:4](../../../src/http/admin_route_tests/queue_progress/basic.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-001](../rules/pause.md#br-pause-001) |

## TST-0172

[`src/http/admin_route_tests/queue_progress/bosma.rs`](../../../src/http/admin_route_tests/queue_progress/bosma.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::bosma::bosma_closing_http_keeps_output_and_persists_accounting`:4](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-HISTORY-009](../rules/history.md#br-history-009) |
| [`http::admin_route_tests::queue_progress::bosma::bosma_complete_requires_or_persists_completion_metrics`:55](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L55) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-005](../rules/calc.md#br-calc-005) |
| [`http::admin_route_tests::queue_progress::bosma::bosma_worker_issue_freezes_order_without_paint_report_or_completion_metrics`:323](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L323) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-004](../rules/run.md#br-run-004) |
| [`http::admin_route_tests::queue_progress::bosma::bosma_can_complete_with_an_image_only_returned_paint_report`:549](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L549) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-005](../rules/calc.md#br-calc-005) |

## TST-0173

[`src/http/admin_route_tests/queue_progress/bosma_astatka.rs`](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::bosma_astatka::bosma_astatka_http_reports_without_changing_running_paused_or_completed_work`:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-009](../rules/history.md#br-history-009) |

## TST-0174

[`src/http/admin_route_tests/queue_progress/correction_integrity.rs`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::correction_integrity::recorded_diameter_cannot_be_cleared_by_omission_or_null`:225](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L225) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::recorded_gross_cannot_be_cleared_by_omission_or_null`:230](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L230) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::recorded_length_cannot_be_replaced_by_kilograms_alone`:235](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L235) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::final_frame_keeps_its_measured_tare`:240](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L240) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::final_frame_keeps_its_measured_tare_after_the_cycle_closes`:259](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L259) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::intermediate_zero_waste_survives_description_replacement_as_a_known_zero`:275](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L275) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::meter_aliases_keep_the_saved_frame_closeable_and_preserve_the_measured_gross`:301](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L301) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::concurrent_description_replacements_keep_the_original_card_and_one_audit_record`:331](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L331) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::historical_final_frame_without_a_tare_remains_correctable`:369](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L369) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`http::admin_route_tests::queue_progress::correction_integrity::peremotka_card_stays_locked_and_out_of_the_healthy_reference`:392](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L392) | o‘tdi [E28](../test-runs.md#e28) | [BR-QR-003](../rules/qr.md#br-qr-003) |

## TST-0175

[`src/http/admin_route_tests/queue_progress/laminatsiya.rs`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::laminatsiya::admin_freeze_request_is_finalized_by_assigned_replacement_worker_safe_stop`:4](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-003](../rules/map.md#br-map-003) |
| [`http::admin_route_tests::queue_progress::laminatsiya::laminatsiya_complete_requires_or_persists_completion_metrics`:538](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L538) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-005](../rules/calc.md#br-calc-005) |
| [`http::admin_route_tests::queue_progress::laminatsiya::finished_goods_stays_free_wip_until_assigned_warehouse_accepts`:672](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L672) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) |
| [`http::admin_route_tests::queue_progress::laminatsiya::laminatsiya_complete_keeps_state_successful_when_progress_print_fails`:889](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L889) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-007](../rules/run.md#br-run-007) |
| [`http::admin_route_tests::queue_progress::laminatsiya::laminatsiya_pause_does_not_persist_leftover_or_order_waste_metrics`:990](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L990) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-005](../rules/calc.md#br-calc-005) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) |
| [`http::admin_route_tests::queue_progress::laminatsiya::laminatsiya_queue_exposes_start_for_waiting_print_wip_behind_unready_queue_head`:1083](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1083) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) |
| [`http::admin_route_tests::queue_progress::laminatsiya::laminatsiya_merge_splices_same_order_wips_and_rejects_another_order`:1375](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1375) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |
| [`http::admin_route_tests::queue_progress::laminatsiya::cold_glue_merge_splices_same_order_wips_and_rejects_another_order`:1380](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1380) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-005](../rules/run.md#br-run-005) |

## TST-0176

[`src/http/admin_route_tests/queue_progress/laminatsiya_notices.rs`](../../../src/http/admin_route_tests/queue_progress/laminatsiya_notices.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::laminatsiya_notices::laminatsiya_complete_with_both_leftovers_stays_in_history`:4](../../../src/http/admin_route_tests/queue_progress/laminatsiya_notices.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-007](../rules/run.md#br-run-007) |

## TST-0177

[`src/http/admin_route_tests/queue_progress/report.rs`](../../../src/http/admin_route_tests/queue_progress/report.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::report::progress_qr_report_marks_processed_qr_as_stale_and_returns_order_flow`:4](../../../src/http/admin_route_tests/queue_progress/report.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-002](../rules/qr.md#br-qr-002) |

## TST-0178

[`src/http/admin_route_tests/queue_progress/resume_after_freeze.rs`](../../../src/http/admin_route_tests/queue_progress/resume_after_freeze.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::resume_after_freeze::unfrozen_order_resumes_saved_resources_without_scans_in_both_queue_modes`:8](../../../src/http/admin_route_tests/queue_progress/resume_after_freeze.rs#L8) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-004](../rules/map.md#br-map-004) |

## TST-0179

[`src/http/admin_route_tests/queue_progress/rezka.rs`](../../../src/http/admin_route_tests/queue_progress/rezka.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::rezka::rezka_roll_complete_skips_issue_frame_qr_and_persists_issue`:404](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L404) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-006](../rules/run.md#br-run-006) |
| [`http::admin_route_tests::queue_progress::rezka::rezka_pause_records_quantities_without_waste_and_fans_out_frames`:585](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L585) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) |
| [`http::admin_route_tests::queue_progress::rezka::rezka_consumes_laminatsiya_wip_and_creates_distinct_frame_wips`:806](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L806) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-006](../rules/run.md#br-run-006) |
| [`http::admin_route_tests::queue_progress::rezka::rezka_astatka_http_captures_session_and_replays_request`:1942](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L1942) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) |

## TST-0180

[`src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs`](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::rezka_prepared_label::bobina_sale_final_roll_survives_reprint_and_order_setting_change`:146](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L146) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`http::admin_route_tests::queue_progress::rezka_prepared_label::bobina_sale_does_not_change_intermediate_rezka`:175](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L175) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`http::admin_route_tests::queue_progress::rezka_prepared_label::single_rezka_frame_prints_without_paddon_and_replay_creates_nothing`:219](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L219) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |
| [`http::admin_route_tests::queue_progress::rezka_prepared_label::single_rezka_frame_local_issue_produces_neither_label_nor_wip`:300](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L300) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |
| [`http::admin_route_tests::queue_progress::rezka_prepared_label::single_rezka_frame_failed_commit_returns_no_prepared_label_or_saved_roll`:318](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L318) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |

## TST-0181

[`src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs`](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::rezka_recorded_outputs::intermediate_rezka_all_individual_rolls_pause_and_resume_without_reusing_output`:489](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs#L489) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) |
| [`http::admin_route_tests::queue_progress::rezka_recorded_outputs::intermediate_rezka_last_card_issue_detaches_and_resumes`:672](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs#L672) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |
| [`http::admin_route_tests::queue_progress::rezka_recorded_outputs::intermediate_rezka_all_cards_issue_detaches_and_resumes_without_qr`:676](../../../src/http/admin_route_tests/queue_progress/rezka_recorded_outputs.rs#L676) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) |

## TST-0182

[`src/http/admin_route_tests/queue_progress/wip_route_continuity.rs`](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::queue_progress::wip_route_continuity::old_qr_lookup_returns_backend_effective_route_without_rewriting_the_batch`:73](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L73) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-001](../rules/qr.md#br-qr-001) |
| [`http::admin_route_tests::queue_progress::wip_route_continuity::unscoped_old_qr_reports_precise_route_failure_and_scoped_lookup_fails_closed`:148](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L148) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-001](../rules/qr.md#br-qr-001) |

## TST-0183

[`src/http/admin_route_tests/raw_materials/assignment_flow.rs`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::raw_materials::assignment_flow::raw_material_assignment_orders_only_return_active_orders`:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |
| [`http::admin_route_tests::raw_materials::assignment_flow::raw_material_assignment_candidates_only_return_assignable_stock`:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |
| [`http::admin_route_tests::raw_materials::assignment_flow::raw_material_assignment_candidates_rank_rulons_by_smallest_leftover`:360](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L360) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-003](../rules/material.md#br-material-003) |
| [`http::admin_route_tests::raw_materials::assignment_flow::raw_material_assignment_candidate_orders_only_return_compatible_orders`:456](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L456) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-016](../rules/stock.md#br-stock-016) |
| [`http::admin_route_tests::raw_materials::assignment_flow::raw_material_routes_assign_and_require_scan_for_queue_start`:577](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L577) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) · [BR-STOCK-016](../rules/stock.md#br-stock-016) |
| [`http::admin_route_tests::raw_materials::assignment_flow::material_taminotchi_raw_material_assignment_rejects_unassigned_item_group`:1431](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1431) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |

## TST-0184

[`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::raw_materials::stock_and_rolls::queue_start_rejects_raw_material_stock_reserved_for_other_order`:99](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L99) | o‘tdi [E04](../test-runs.md#e04) | [BR-RUN-001](../rules/run.md#br-run-001) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::queue_start_commit_failure_does_not_reserve_raw_material_stock`:216](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L216) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::raw_material_assignment_checks_rulon_size_for_pechat_orders`:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-STOCK-016](../rules/stock.md#br-stock-016) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::optional_rulon_policy_requires_scan_once_material_is_assigned`:494](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L494) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::raw_material_assignment_limits_laminatsiya_roll_width_to_ten_mm_below_and_forty_mm_above_order`:731](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L731) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-003](../rules/material.md#br-material-003) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent`:884](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L884) | o‘tdi [E04](../test-runs.md#e04) | [BR-ACCESS-012](../rules/access.md#br-access-012) · [BR-MATERIAL-002](../rules/material.md#br-material-002) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::admin_raw_material_stock_lists_new_stock_model`:975](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L975) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-012](../rules/stock.md#br-stock-012) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::material_taminotchi_can_list_raw_material_stock_for_assignment`:1000](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1000) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-012](../rules/stock.md#br-stock-012) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::material_taminotchi_can_correct_available_raw_material_without_changing_identity`:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-013](../rules/stock.md#br-stock-013) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope`:1124](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-014](../rules/stock.md#br-stock-014) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::admin_reprints_raw_material_without_warehouse_assignment`:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-015](../rules/stock.md#br-stock-015) |
| [`http::admin_route_tests::raw_materials::stock_and_rolls::material_taminotchi_reprints_existing_assigned_raw_material_identity`:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269) | o‘tdi [E04](../test-runs.md#e04) | [BR-STOCK-015](../rules/stock.md#br-stock-015) |

## TST-0185

[`src/http/admin_route_tests/raw_materials/unlink.rs`](../../../src/http/admin_route_tests/raw_materials/unlink.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::raw_materials::unlink::raw_material_assignment_can_be_unlinked_before_start`:4](../../../src/http/admin_route_tests/raw_materials/unlink.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`http::admin_route_tests::raw_materials::unlink::raw_material_assignment_unlink_rejects_started_stock`:115](../../../src/http/admin_route_tests/raw_materials/unlink.rs#L115) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |

## TST-0186

[`src/http/admin_route_tests/rezka_master.rs`](../../../src/http/admin_route_tests/rezka_master.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::rezka_master::rezka_master_daily_history_is_scoped_by_producer_date_and_cursor`:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) | o‘tdi [E03](../test-runs.md#e03) | [BR-HISTORY-001](../rules/history.md#br-history-001) |
| [`http::admin_route_tests::rezka_master::rezka_master_login_grants_only_cut_apparatus_and_scoped_routes`:90](../../../src/http/admin_route_tests/rezka_master.rs#L90) | o‘tdi [E03](../test-runs.md#e03) | [BR-ACCESS-004](../rules/access.md#br-access-004) · [BR-MACHINE-001](../rules/machine.md#br-machine-001) |
| [`http::admin_route_tests::rezka_master::rezka_master_changes_only_cut_worker_access_and_detects_stale_choices`:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) | o‘tdi [E03](../test-runs.md#e03) | [BR-MACHINE-002](../rules/machine.md#br-machine-002) |
| [`http::admin_route_tests::rezka_master::reassignment_blocks_only_running_work_for_that_worker_on_removed_machines`:364](../../../src/http/admin_route_tests/rezka_master.rs#L364) | o‘tdi [E03](../test-runs.md#e03) | [BR-MACHINE-002](../rules/machine.md#br-machine-002) |
| [`http::admin_route_tests::rezka_master::rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope`:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) | o‘tdi [E03](../test-runs.md#e03) | [BR-MACHINE-003](../rules/machine.md#br-machine-003) · [BR-MACHINE-004](../rules/machine.md#br-machine-004) |

## TST-0187

[`src/http/admin_route_tests/rezka_output_report.rs`](../../../src/http/admin_route_tests/rezka_output_report.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::rezka_output_report::rezka_output_report_reads_only_the_active_card_and_preserves_saved_slots`:216](../../../src/http/admin_route_tests/rezka_output_report.rs#L216) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-001](../rules/rezka.md#br-rezka-001) |
| [`http::admin_route_tests::rezka_output_report::rezka_output_report_rejects_unassigned_workers_before_card_reads`:281](../../../src/http/admin_route_tests/rezka_output_report.rs#L281) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-001](../rules/rezka.md#br-rezka-001) |
| [`http::admin_route_tests::rezka_output_report::rezka_output_report_rejects_paused_frozen_missing_and_changed_cycles_as_conflicts`:304](../../../src/http/admin_route_tests/rezka_output_report.rs#L304) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-001](../rules/rezka.md#br-rezka-001) |
| [`http::admin_route_tests::rezka_output_report::rezka_output_report_reads_one_legacy_input_for_missing_contained_kadr_count`:362](../../../src/http/admin_route_tests/rezka_output_report.rs#L362) | o‘tdi [E04](../test-runs.md#e04) | [BR-REZKA-001](../rules/rezka.md#br-rezka-001) |

## TST-0188

[`src/http/admin_route_tests/sales_permissions.rs`](../../../src/http/admin_route_tests/sales_permissions.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::sales_permissions::sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations`:4](../../../src/http/admin_route_tests/sales_permissions.rs#L4) | o‘tdi [E24](../test-runs.md#e24) | [BR-ACCESS-006](../rules/access.md#br-access-006) |
| [`http::admin_route_tests::sales_permissions::sales_creates_only_customers_and_finished_products`:116](../../../src/http/admin_route_tests/sales_permissions.rs#L116) | o‘tdi [E24](../test-runs.md#e24) | [BR-CATALOG-009](../rules/catalog.md#br-catalog-009) |
| [`http::admin_route_tests::sales_permissions::sales_order_creation_catalog_requests_pass_authorization`:268](../../../src/http/admin_route_tests/sales_permissions.rs#L268) | o‘tdi [E24](../test-runs.md#e24) | [BR-ACCESS-006](../rules/access.md#br-access-006) |
| [`private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets`:301](../../../src/http/admin_route_tests/sales_permissions.rs#L301) | bajarilishi tasdiqlanmadi | [BR-SYNC-003](../rules/sync.md#br-sync-003) |

## TST-0189

[`src/http/admin_route_tests/suppliers_customers.rs`](../../../src/http/admin_route_tests/suppliers_customers.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::suppliers_customers::item_cover_upload_checks_permissions_and_payload`:4](../../../src/http/admin_route_tests/suppliers_customers.rs#L4) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-008](../rules/catalog.md#br-catalog-008) |
| [`http::admin_route_tests::suppliers_customers::admin_customers_and_items_read_like_go`:165](../../../src/http/admin_route_tests/suppliers_customers.rs#L165) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) |
| [`http::admin_route_tests::suppliers_customers::admin_customer_list_passes_query_to_read_port`:243](../../../src/http/admin_route_tests/suppliers_customers.rs#L243) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) |
