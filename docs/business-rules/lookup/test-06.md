# Testlar · 06

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-05.md) · [Keyingi](test-07.md)

## TST-0136

[`src/http/admin_route_tests/factory_locations.rs`](../../../src/http/admin_route_tests/factory_locations.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::factory_locations::admin_factory_location_flow_keeps_identity_when_apparatus_changes`:6](../../../src/http/admin_route_tests/factory_locations.rs#L6) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-010](../rules/machine.md#br-machine-010) |

## TST-0137

[`src/http/admin_route_tests/inventory_live.rs`](../../../src/http/admin_route_tests/inventory_live.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`inventory_live_material_scope_deltas_resume_and_revocation`:144](../../../src/http/admin_route_tests/inventory_live.rs#L144) | bajarilishi tasdiqlanmadi | [BR-STOCK-008](../rules/stock.md#br-stock-008) |

## TST-0138

[`src/http/admin_route_tests/inventory_movements.rs`](../../../src/http/admin_route_tests/inventory_movements.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::inventory_movements::preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials`:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-004](../rules/stock.md#br-stock-004) |
| [`http::admin_route_tests::inventory_movements::assigned_warehouse_users_complete_bilateral_inventory_transfer`:100](../../../src/http/admin_route_tests/inventory_movements.rs#L100) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-006](../rules/stock.md#br-stock-006) |
| [`http::admin_route_tests::inventory_movements::state_relocation_preserves_custody_and_quantity`:222](../../../src/http/admin_route_tests/inventory_movements.rs#L222) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-002](../rules/stock.md#br-stock-002) |

## TST-0139

[`src/http/admin_route_tests/item_groups.rs`](../../../src/http/admin_route_tests/item_groups.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::item_groups::admin_item_group_tree_returns_parent_shape`:4](../../../src/http/admin_route_tests/item_groups.rs#L4) | o‘tdi [E18](../test-runs.md#e18) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) |
| [`http::admin_route_tests::item_groups::admin_item_group_create_returns_item_group_shape`:23](../../../src/http/admin_route_tests/item_groups.rs#L23) | o‘tdi [E18](../test-runs.md#e18) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) |
| [`http::admin_route_tests::item_groups::admin_item_group_parent_move_returns_item_group_shape`:60](../../../src/http/admin_route_tests/item_groups.rs#L60) | o‘tdi [E18](../test-runs.md#e18) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) |

## TST-0140

[`src/http/admin_route_tests/layer_roll_readings.rs`](../../../src/http/admin_route_tests/layer_roll_readings.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`mixed_roll_journal_postgres`:11](../../../src/http/admin_route_tests/layer_roll_readings.rs#L11) | ignore, ishlatilmadi | [BR-MATERIAL-008](../rules/material.md#br-material-008) |

## TST-0141

[`src/http/admin_route_tests/material_start_receipt.rs`](../../../src/http/admin_route_tests/material_start_receipt.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::material_start_receipt::active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake`:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-004](../rules/material.md#br-material-004) · [BR-MATERIAL-005](../rules/material.md#br-material-005) |
| [`http::admin_route_tests::material_start_receipt::material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan`:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-004](../rules/material.md#br-material-004) |
| [`http::admin_route_tests::material_start_receipt::material_start_receipt_rejects_unassigned_operator_and_unassigned_barcode`:452](../../../src/http/admin_route_tests/material_start_receipt.rs#L452) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-004](../rules/material.md#br-material-004) |
| [`http::admin_route_tests::material_start_receipt::material_start_receipt_rechecks_order_freeze_before_moving_material`:493](../../../src/http/admin_route_tests/material_start_receipt.rs#L493) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-004](../rules/material.md#br-material-004) |
| [`http::admin_route_tests::material_start_receipt::material_start_receipt_rechecks_deliverer_permission_after_selection`:553](../../../src/http/admin_route_tests/material_start_receipt.rs#L553) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-004](../rules/material.md#br-material-004) |
| [`http::admin_route_tests::material_start_receipt::scanned_plan_store_error_preserves_committed_start`:605](../../../src/http/admin_route_tests/material_start_receipt.rs#L605) | o‘tdi [E04](../test-runs.md#e04) | [BR-MATERIAL-001](../rules/material.md#br-material-001) |

## TST-0142

[`src/http/admin_route_tests/opening_wip.rs`](../../../src/http/admin_route_tests/opening_wip.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::opening_wip::opening_wip_admin_delete_accepts_query_without_body`:6](../../../src/http/admin_route_tests/opening_wip.rs#L6) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-004](../rules/wip.md#br-wip-004) |
| [`http::admin_route_tests::opening_wip::opening_wip_qr_report_finds_batch_without_apparatus_or_order`:77](../../../src/http/admin_route_tests/opening_wip.rs#L77) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |
| [`http::admin_route_tests::opening_wip::opening_wip_worker_lookup_is_qr_exact_and_apparatus_scoped`:149](../../../src/http/admin_route_tests/opening_wip.rs#L149) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |
| [`http::admin_route_tests::opening_wip::opening_wip_from_print_source_reopens_completed_lamination`:374](../../../src/http/admin_route_tests/opening_wip.rs#L374) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-003](../rules/wip.md#br-wip-003) |

## TST-0143

[`src/http/admin_route_tests/order_alerts.rs`](../../../src/http/admin_route_tests/order_alerts.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::order_alerts::order_alert_material_routes_by_role_and_reuses_retry_id`:78](../../../src/http/admin_route_tests/order_alerts.rs#L78) | o‘tdi [E04](../test-runs.md#e04) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |
| [`http::admin_route_tests::order_alerts::order_alert_qolip_skips_blocked_and_removed_recipients`:113](../../../src/http/admin_route_tests/order_alerts.rs#L113) | o‘tdi [E04](../test-runs.md#e04) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |
| [`http::admin_route_tests::order_alerts::order_alert_partial_failure_can_retry_without_duplicate_messages`:170](../../../src/http/admin_route_tests/order_alerts.rs#L170) | o‘tdi [E04](../test-runs.md#e04) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |
| [`http::admin_route_tests::order_alerts::order_alert_reports_missing_recipients_and_rejects_invalid_targets`:206](../../../src/http/admin_route_tests/order_alerts.rs#L206) | o‘tdi [E04](../test-runs.md#e04) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |
| [`http::admin_route_tests::order_alerts::order_alert_queues_telegram_by_role_with_dedup_and_internal_delivery`:321](../../../src/http/admin_route_tests/order_alerts.rs#L321) | o‘tdi [E04](../test-runs.md#e04) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |

## TST-0144

[`src/http/admin_route_tests/order_edit.rs`](../../../src/http/admin_route_tests/order_edit.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::order_edit::order_summary_reads_saved_calculation_when_editing_is_blocked`:68](../../../src/http/admin_route_tests/order_edit.rs#L68) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-012](../rules/history.md#br-history-012) |
| [`http::admin_route_tests::order_edit::order_edit_route_authorization_stale_form_and_existing_order_update`:142](../../../src/http/admin_route_tests/order_edit.rs#L142) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-002](../rules/map.md#br-map-002) |
| [`http::admin_route_tests::order_edit::sales_order_edit_preserves_stale_form_and_material_guards`:147](../../../src/http/admin_route_tests/order_edit.rs#L147) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-002](../rules/map.md#br-map-002) |
| [`http::admin_route_tests::order_edit::brigader_order_edit_preserves_stale_form_and_material_guards`:152](../../../src/http/admin_route_tests/order_edit.rs#L152) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-002](../rules/map.md#br-map-002) |

## TST-0145

[`src/http/admin_route_tests/order_pages.rs`](../../../src/http/admin_route_tests/order_pages.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::order_pages::stage_participants_is_admin_only_and_scoped_to_the_order_stage`:10](../../../src/http/admin_route_tests/order_pages.rs#L10) | o‘tdi [E27](../test-runs.md#e27) | [BR-HISTORY-003](../rules/history.md#br-history-003) |
| [`http::admin_route_tests::order_pages::admin_order_detail_loads_creation_time_only_for_the_requested_order`:83](../../../src/http/admin_route_tests/order_pages.rs#L83) | o‘tdi [E27](../test-runs.md#e27) | [BR-HISTORY-012](../rules/history.md#br-history-012) · [BR-SYNC-012](../rules/sync.md#br-sync-012) |
| [`http::admin_route_tests::order_pages::admin_order_pages_reject_intake_read_invalidated_during_list`:244](../../../src/http/admin_route_tests/order_pages.rs#L244) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`http::admin_route_tests::order_pages::admin_order_pages_move_includes_unassigned_print_alternatives`:385](../../../src/http/admin_route_tests/order_pages.rs#L385) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`http::admin_route_tests::order_pages::admin_order_pages_preserve_order_and_reject_changed_cursors`:430](../../../src/http/admin_route_tests/order_pages.rs#L430) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`http::admin_route_tests::order_pages::admin_order_pages_search_keeps_eligible_queue_positions_in_both_policies`:624](../../../src/http/admin_route_tests/order_pages.rs#L624) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`http::admin_route_tests::order_pages::admin_order_pages_audit_keeps_global_counts_and_pages_findings`:871](../../../src/http/admin_route_tests/order_pages.rs#L871) | o‘tdi [E27](../test-runs.md#e27) | [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`http::admin_route_tests::order_pages::admin_order_pages_validate_window_and_keep_details_scoped`:962](../../../src/http/admin_route_tests/order_pages.rs#L962) | o‘tdi [E27](../test-runs.md#e27) | [BR-SYNC-010](../rules/sync.md#br-sync-010) · [BR-SYNC-012](../rules/sync.md#br-sync-012) |
| [`http::admin_route_tests::order_pages::admin_order_pages_archive_uses_summaries_and_loads_one_history`:1001](../../../src/http/admin_route_tests/order_pages.rs#L1001) | o‘tdi [E27](../test-runs.md#e27) | [BR-HISTORY-012](../rules/history.md#br-history-012) · [BR-SYNC-010](../rules/sync.md#br-sync-010) · [BR-SYNC-012](../rules/sync.md#br-sync-012) |

## TST-0146

[`src/http/admin_route_tests/output_stats.rs`](../../../src/http/admin_route_tests/output_stats.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::output_stats::output_stats_authentication_and_scope_are_isolated_per_request`:116](../../../src/http/admin_route_tests/output_stats.rs#L116) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`http::admin_route_tests::output_stats::output_stats_rejects_bad_queries_and_mutating_methods_before_store_access`:162](../../../src/http/admin_route_tests/output_stats.rs#L162) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`http::admin_route_tests::output_stats::output_stats_unsupported_store_returns_error_instead_of_empty_success`:195](../../../src/http/admin_route_tests/output_stats.rs#L195) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`http::admin_route_tests::output_stats::output_stats_map_manage_uses_existing_global_read_permission`:210](../../../src/http/admin_route_tests/output_stats.rs#L210) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |

## TST-0147

[`src/http/admin_route_tests/paddon_cross_apparatus.rs`](../../../src/http/admin_route_tests/paddon_cross_apparatus.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`paddon_cross_apparatus_http_uses_current_server_scope_and_refreshes_mutation_candidates`:57](../../../src/http/admin_route_tests/paddon_cross_apparatus.rs#L57) | DB bajarilmadi | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) |

## TST-0148

[`src/http/admin_route_tests/paddon_management.rs`](../../../src/http/admin_route_tests/paddon_management.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::paddon_management::paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it`:6](../../../src/http/admin_route_tests/paddon_management.rs#L6) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-002](../rules/paddon.md#br-paddon-002) |

## TST-0149

[`src/http/admin_route_tests/paddon_qr_print.rs`](../../../src/http/admin_route_tests/paddon_qr_print.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::paddon_qr_print::paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon`:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) |
| [`http::admin_route_tests::paddon_qr_print::paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions`:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) |
| [`http::admin_route_tests::paddon_qr_print::paddon_qr_print_requires_a_valid_existing_code_and_preserves_mutation_permissions`:259](../../../src/http/admin_route_tests/paddon_qr_print.rs#L259) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) |
| [`http::admin_route_tests::paddon_qr_print::paddon_qr_first_print_only_offers_closing_to_an_authorized_cut_worker`:308](../../../src/http/admin_route_tests/paddon_qr_print.rs#L308) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) |

## TST-0150

[`src/http/admin_route_tests/paddon_unlock.rs`](../../../src/http/admin_route_tests/paddon_unlock.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::paddon_unlock::paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting`:7](../../../src/http/admin_route_tests/paddon_unlock.rs#L7) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) |

## TST-0151

[`src/http/admin_route_tests/paddon_visibility.rs`](../../../src/http/admin_route_tests/paddon_visibility.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::paddon_visibility::paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing`:7](../../../src/http/admin_route_tests/paddon_visibility.rs#L7) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-PADDON-002](../rules/paddon.md#br-paddon-002) |

## TST-0152

[`src/http/admin_route_tests/pending_orders.rs`](../../../src/http/admin_route_tests/pending_orders.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::pending_orders::pending_orders_deny_workers_list_image_and_completion`:13](../../../src/http/admin_route_tests/pending_orders.rs#L13) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-007](../rules/map.md#br-map-007) |
| [`pending_orders_postgres_atomic_completion_and_worker_isolation`:49](../../../src/http/admin_route_tests/pending_orders.rs#L49) | ignore, ishlatilmadi | [BR-MAP-007](../rules/map.md#br-map-007) |

## TST-0153

[`src/http/admin_route_tests/preparation.rs`](../../../src/http/admin_route_tests/preparation.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::preparation::scanned_preparation_notes_allow_rezka_roles_without_granting_note_edits`:4](../../../src/http/admin_route_tests/preparation.rs#L4) | o‘tdi [E11](../test-runs.md#e11) | [BR-HISTORY-008](../rules/history.md#br-history-008) |
| [`preparation_receipt_reprint_and_scanned_note_visibility_are_scoped`:34](../../../src/http/admin_route_tests/preparation.rs#L34) | DB bajarilmadi | [BR-HISTORY-008](../rules/history.md#br-history-008) |
| [`http::admin_route_tests::preparation::preparation_production_journal_requires_master_capability_and_valid_paging`:224](../../../src/http/admin_route_tests/preparation.rs#L224) | o‘tdi [E16](../test-runs.md#e16) | [BR-SYNC-009](../rules/sync.md#br-sync-009) |

## TST-0154

[`src/http/admin_route_tests/preparation_apparatus_settings.rs`](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation_apparatus_settings_persist_for_the_authenticated_master`:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) | ignore, ishlatilmadi | [BR-PREP-003](../rules/prep.md#br-prep-003) · [BR-PREP-004](../rules/prep.md#br-prep-004) · [BR-PREP-005](../rules/prep.md#br-prep-005) · [BR-PREP-007](../rules/prep.md#br-prep-007) |

## TST-0155

[`src/http/admin_route_tests/preparation_orders.rs`](../../../src/http/admin_route_tests/preparation_orders.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls`:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) | DB bajarilmadi | [BR-CUT-001](../rules/cut.md#br-cut-001) · [BR-CUT-002](../rules/cut.md#br-cut-002) · [BR-CUT-003](../rules/cut.md#br-cut-003) · [BR-CUT-004](../rules/cut.md#br-cut-004) · [BR-CUT-005](../rules/cut.md#br-cut-005) · [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-CUT-007](../rules/cut.md#br-cut-007) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009) · [BR-CUT-011](../rules/cut.md#br-cut-011) · [BR-WASTE-001](../rules/waste.md#br-waste-001) |
| [`preparation_orders_detail_and_reassignment_recheck_current_master_scope`:1627](../../../src/http/admin_route_tests/preparation_orders.rs#L1627) | DB bajarilmadi | [BR-PREP-002](../rules/prep.md#br-prep-002) |

## TST-0156

[`src/http/admin_route_tests/production_map_save_order.rs`](../../../src/http/admin_route_tests/production_map_save_order.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::production_map_save_order::production_map_save_with_order_saves_map_and_template`:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-006](../rules/map.md#br-map-006) |
| [`http::admin_route_tests::production_map_save_order::production_map_auto_open_reuses_automatic_routing_and_saves_order`:298](../../../src/http/admin_route_tests/production_map_save_order.rs#L298) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-006](../rules/map.md#br-map-006) |
| [`http::admin_route_tests::production_map_save_order::production_map_sequence_move_versions_retries_and_strict_input`:1025](../../../src/http/admin_route_tests/production_map_save_order.rs#L1025) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) |
| [`http::admin_route_tests::production_map_save_order::production_map_sequence_rejects_unknown_and_wrong_apparatus_orders`:1080](../../../src/http/admin_route_tests/production_map_save_order.rs#L1080) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-005](../rules/queue.md#br-queue-005) |
| [`http::admin_route_tests::production_map_save_order::production_map_save_with_order_rolls_back_map_when_template_store_fails`:1368](../../../src/http/admin_route_tests/production_map_save_order.rs#L1368) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-006](../rules/map.md#br-map-006) |
| [`http::admin_route_tests::production_map_save_order::production_map_order_image_view_serves_photo_linked_at_order_open`:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-013](../rules/history.md#br-history-013) |

## TST-0157

[`src/http/admin_route_tests/production_map_validation.rs`](../../../src/http/admin_route_tests/production_map_validation.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::production_map_validation::production_map_allows_laminatsiya_at_1050_rubber`:68](../../../src/http/admin_route_tests/production_map_validation.rs#L68) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-009](../rules/map.md#br-map-009) |

## TST-0158

[`src/http/admin_route_tests/progress_qr_order_control.rs`](../../../src/http/admin_route_tests/progress_qr_order_control.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::progress_qr_order_control::worker_progress_qr_checks_global_freeze_before_downstream_route`:13](../../../src/http/admin_route_tests/progress_qr_order_control.rs#L13) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-001](../rules/qr.md#br-qr-001) |

## TST-0159

[`src/http/admin_route_tests/qolip_alternative_sets.rs`](../../../src/http/admin_route_tests/qolip_alternative_sets.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_alternative_sets::qolip_alternative_sets_accept_one_complete_batch_and_reject_mixing`:4](../../../src/http/admin_route_tests/qolip_alternative_sets.rs#L4) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) |

## TST-0160

[`src/http/admin_route_tests/qolip_automatic_start.rs`](../../../src/http/admin_route_tests/qolip_automatic_start.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_automatic_start::qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access`:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) |
| [`http::admin_route_tests::qolip_automatic_start::qolip_automatic_start_ready_read_is_non_mutating_and_start_records_physical_set`:271](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L271) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) |
| [`http::admin_route_tests::qolip_automatic_start::qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input`:492](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L492) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) |
| [`http::admin_route_tests::qolip_automatic_start::qolip_automatic_start_multi_product_requires_one_common_complete_set_and_extensions`:594](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L594) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) |
| [`http::admin_route_tests::qolip_automatic_start::qolip_automatic_start_readiness_remains_independent_from_material_assignment_gate`:827](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L827) | o‘tdi [E04](../test-runs.md#e04) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) |

## TST-0161

[`src/http/admin_route_tests/qolip_blocks.rs`](../../../src/http/admin_route_tests/qolip_blocks.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_blocks::qolip_block_rename_preserves_existing_locations`:7](../../../src/http/admin_route_tests/qolip_blocks.rs#L7) | o‘tdi [E24](../test-runs.md#e24) | [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) |

## TST-0162

[`src/http/admin_route_tests/qolip_cell_qr.rs`](../../../src/http/admin_route_tests/qolip_cell_qr.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::qolip_cell_qr::qolip_cell_qr_print_reuses_same_payload_for_same_cell`:8](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L8) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) |
| [`http::admin_route_tests::qolip_cell_qr::qolip_cell_qr_lookup_forbidden_block_does_not_create_qr_row`:99](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L99) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) |
| [`http::admin_route_tests::qolip_cell_qr::qolip_code_qr_print_scan_and_validate_preserve_slash_code`:120](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L120) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) |
| [`http::admin_route_tests::qolip_cell_qr::qolip_scan_distinguishes_cell_and_qolip_with_location`:240](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L240) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) |
| [`http::admin_route_tests::qolip_cell_qr::qolip_product_delete_is_blocked_by_open_checkout_and_removes_free_location`:363](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L363) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) |
| [`http::admin_route_tests::qolip_cell_qr::material_order_mold_information_is_read_only`:648](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L648) | o‘tdi [E11](../test-runs.md#e11) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) |
