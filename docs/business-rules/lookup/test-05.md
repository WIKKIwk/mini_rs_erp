# Testlar · 05

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-04.md) · [Keyingi](test-06.md)

## TST-0109

[`src/db/tests/material_link_requests.rs`](../../../src/db/tests/material_link_requests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`material_link_permissions_and_explicit_selection`:70](../../../src/db/tests/material_link_requests.rs#L70) | DB bajarilmadi | [BR-MATERIAL-006](../rules/material.md#br-material-006) |

## TST-0110

[`src/db/tests/mini_order.rs`](../../../src/db/tests/mini_order.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_print_side_updates_closed_order_and_remembers_its_layout`:10](../../../src/db/tests/mini_order.rs#L10) | DB bajarilmadi | [BR-PLAN-009](../rules/plan.md#br-plan-009) |

## TST-0111

[`src/db/tests/paddon_cross_apparatus.rs`](../../../src/db/tests/paddon_cross_apparatus.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`paddon_cross_apparatus_receipt_preserves_each_rolls_producer_and_stock_identity`:184](../../../src/db/tests/paddon_cross_apparatus.rs#L184) | DB bajarilmadi | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) |
| [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches`:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302) | DB bajarilmadi | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) |

## TST-0112

[`src/db/tests/paddon_movement.rs`](../../../src/db/tests/paddon_movement.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`paddon_free_movement_is_atomic_audited_and_preserves_receipts`:5](../../../src/db/tests/paddon_movement.rs#L5) | DB bajarilmadi | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) |

## TST-0113

[`src/db/tests/paddon_print_lock.rs`](../../../src/db/tests/paddon_print_lock.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs`:14](../../../src/db/tests/paddon_print_lock.rs#L14) | DB bajarilmadi | [BR-PADDON-007](../rules/paddon.md#br-paddon-007) |

## TST-0114

[`src/db/tests/paddon_receipt.rs`](../../../src/db/tests/paddon_receipt.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_werka_paddon_receipt_atomic_retry_and_locks`:7](../../../src/db/tests/paddon_receipt.rs#L7) | DB bajarilmadi | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) |

## TST-0115

[`src/db/tests/paddon_transfer.rs`](../../../src/db/tests/paddon_transfer.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically`:19](../../../src/db/tests/paddon_transfer.rs#L19) | DB bajarilmadi | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) |

## TST-0116

[`src/db/tests/paddon_unlock.rs`](../../../src/db/tests/paddon_unlock.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors`:5](../../../src/db/tests/paddon_unlock.rs#L5) | DB bajarilmadi | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) |

## TST-0117

[`src/db/tests/paddon_visibility.rs`](../../../src/db/tests/paddon_visibility.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_paddon_visibility_filters_before_limit_and_persists_independent_settings`:5](../../../src/db/tests/paddon_visibility.rs#L5) | DB bajarilmadi | [BR-PADDON-002](../rules/paddon.md#br-paddon-002) |

## TST-0118

[`src/db/tests/paddon_weights.rs`](../../../src/db/tests/paddon_weights.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts`:6](../../../src/db/tests/paddon_weights.rs#L6) | DB bajarilmadi | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |

## TST-0119

[`src/db/tests/preparation.rs`](../../../src/db/tests/preparation.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation_order_catalog_filters_each_assigned_material`:15](../../../src/db/tests/preparation.rs#L15) | DB bajarilmadi | [BR-PREP-001](../rules/prep.md#br-prep-001) |
| [`preparation_material_warehouse_options_are_fresh_and_owner_scoped`:98](../../../src/db/tests/preparation.rs#L98) | DB bajarilmadi | [BR-PREP-009](../rules/prep.md#br-prep-009) |
| [`preparation_material_stock_lists_scoped_lots_and_untruncated_ledger_totals`:143](../../../src/db/tests/preparation.rs#L143) | DB bajarilmadi | [BR-PREP-016](../rules/prep.md#br-prep-016) |
| [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope`:289](../../../src/db/tests/preparation.rs#L289) | DB bajarilmadi | [BR-PREP-014](../rules/prep.md#br-prep-014) · [BR-PREP-015](../rules/prep.md#br-prep-015) |
| [`preparation_receipt_reversal_is_append_only_and_guarded`:662](../../../src/db/tests/preparation.rs#L662) | DB bajarilmadi | [BR-PREP-013](../rules/prep.md#br-prep-013) |
| [`preparation_snapshot_lists_shared_raw_catalog_and_balances`:872](../../../src/db/tests/preparation.rs#L872) | DB bajarilmadi | [BR-PREP-016](../rules/prep.md#br-prep-016) |
| [`preparation_child_warehouse_receipt_lands_in_child`:1375](../../../src/db/tests/preparation.rs#L1375) | DB bajarilmadi | [BR-PREP-011](../rules/prep.md#br-prep-011) |

## TST-0120

[`src/db/tests/raw_material_split.rs`](../../../src/db/tests/raw_material_split.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage`:52](../../../src/db/tests/raw_material_split.rs#L52) | DB bajarilmadi | [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-SPLIT-001](../rules/split.md#br-split-001) · [BR-SPLIT-003](../rules/split.md#br-split-003) · [BR-SPLIT-005](../rules/split.md#br-split-005) |
| [`verify_guided_rezka`:530](../../../src/db/tests/raw_material_split.rs#L530) | DB bajarilmadi | [BR-CUT-010](../rules/cut.md#br-cut-010) |

## TST-0121

[`src/db/tests/rezka_lineage_cutover.rs`](../../../src/db/tests/rezka_lineage_cutover.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`rezka_lineage_payload_cutover_backfills_and_drops_mirrors`:38](../../../src/db/tests/rezka_lineage_cutover.rs#L38) | DB bajarilmadi | [BR-QR-002](../rules/qr.md#br-qr-002) · [BR-RUN-005](../rules/run.md#br-run-005) |

## TST-0122

[`src/db/tests/training_workspace.rs`](../../../src/db/tests/training_workspace.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`deleting_training_order_removes_only_its_queue_states`:22](../../../src/db/tests/training_workspace.rs#L22) | DB bajarilmadi | [BR-TRAIN-002](../rules/train.md#br-train-002) |
| [`training_map_save_requires_existing_primary_and_alternative_apparatus_ids`:136](../../../src/db/tests/training_workspace.rs#L136) | DB bajarilmadi | [BR-TRAIN-002](../rules/train.md#br-train-002) |

## TST-0123

[`src/google_sheets/tests.rs`](../../../src/google_sheets/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`google_sheets::tests::order_sheet_row_matches_legacy_excel_columns`:12](../../../src/google_sheets/tests.rs#L12) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-016](../rules/map.md#br-map-016) |
| [`google_sheets::tests::order_sheet_row_marks_flexo_orders_with_f`:91](../../../src/google_sheets/tests.rs#L91) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-016](../rules/map.md#br-map-016) |
| [`google_sheets::tests::missing_order_rows_skips_existing_sheet_codes`:136](../../../src/google_sheets/tests.rs#L136) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-016](../rules/map.md#br-map-016) |
| [`google_sheets::tests::multi_product_order_sheet_uses_combined_width`:236](../../../src/google_sheets/tests.rs#L236) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-016](../rules/map.md#br-map-016) |

## TST-0124

[`src/http/admin_route_tests/active_paddon.rs`](../../../src/http/admin_route_tests/active_paddon.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::active_paddon::paddon_delete_requires_write_access_and_valid_input`:7](../../../src/http/admin_route_tests/active_paddon.rs#L7) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-001](../rules/paddon.md#br-paddon-001) |
| [`http::admin_route_tests::active_paddon::active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user`:43](../../../src/http/admin_route_tests/active_paddon.rs#L43) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |
| [`http::admin_route_tests::active_paddon::active_paddon_rejects_non_cut_apparatus_even_for_admin`:142](../../../src/http/admin_route_tests/active_paddon.rs#L142) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |
| [`http::admin_route_tests::active_paddon::worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus`:158](../../../src/http/admin_route_tests/active_paddon.rs#L158) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |

## TST-0125

[`src/http/admin_route_tests/admin_edge_cases.rs`](../../../src/http/admin_route_tests/admin_edge_cases.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::admin_edge_cases::admin_item_create_returns_conflict_for_duplicate_code`:265](../../../src/http/admin_route_tests/admin_edge_cases.rs#L265) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) |
| [`http::admin_route_tests::admin_edge_cases::admin_item_detail_and_update_are_admin_only`:318](../../../src/http/admin_route_tests/admin_edge_cases.rs#L318) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) |
| [`http::admin_route_tests::admin_edge_cases::admin_item_delete_returns_conflict_while_item_is_in_active_order`:415](../../../src/http/admin_route_tests/admin_edge_cases.rs#L415) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-005](../rules/catalog.md#br-catalog-005) |

## TST-0126

[`src/http/admin_route_tests/apparatus_aasx.rs`](../../../src/http/admin_route_tests/apparatus_aasx.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`authenticated_canonical_apparatus_routes_commit_only_through_postgres_service`:14](../../../src/http/admin_route_tests/apparatus_aasx.rs#L14) | DB bajarilmadi | [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-008](../rules/machine.md#br-machine-008) |

## TST-0127

[`src/http/admin_route_tests/apparatus_collections.rs`](../../../src/http/admin_route_tests/apparatus_collections.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::apparatus_collections::admin_creates_and_lists_custom_apparatus_collection_without_mutating_apparatus`:4](../../../src/http/admin_route_tests/apparatus_collections.rs#L4) | o‘tdi [E18](../test-runs.md#e18) | [BR-MACHINE-009](../rules/machine.md#br-machine-009) |
| [`http::admin_route_tests::apparatus_collections::collection_update_and_delete_require_current_revision`:78](../../../src/http/admin_route_tests/apparatus_collections.rs#L78) | o‘tdi [E19](../test-runs.md#e19) | [BR-MACHINE-009](../rules/machine.md#br-machine-009) |

## TST-0128

[`src/http/admin_route_tests/auth_roles.rs`](../../../src/http/admin_route_tests/auth_roles.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::auth_roles::admin_capabilities_returns_role_builder_catalog`:60](../../../src/http/admin_route_tests/auth_roles.rs#L60) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-007](../rules/access.md#br-access-007) |
| [`http::admin_route_tests::auth_roles::admin_roles_can_list_system_roles_and_save_custom_packages`:103](../../../src/http/admin_route_tests/auth_roles.rs#L103) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-007](../rules/access.md#br-access-007) |
| [`http::admin_route_tests::auth_roles::admin_roles_hide_legacy_custom_roles_that_conflict_with_system_roles`:164](../../../src/http/admin_route_tests/auth_roles.rs#L164) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-007](../rules/access.md#br-access-007) |
| [`http::admin_route_tests::auth_roles::admin_rejects_material_system_role_on_customer_directory_ref`:199](../../../src/http/admin_route_tests/auth_roles.rs#L199) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-012](../rules/access.md#br-access-012) |
| [`http::admin_route_tests::auth_roles::admin_creates_material_taminotchi_with_seventy_prefix_code`:222](../../../src/http/admin_route_tests/auth_roles.rs#L222) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-012](../rules/access.md#br-access-012) |
| [`http::admin_route_tests::auth_roles::admin_role_assignment_limits_runtime_capabilities`:382](../../../src/http/admin_route_tests/auth_roles.rs#L382) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-008](../rules/access.md#br-access-008) |
| [`http::admin_route_tests::auth_roles::login_returns_effective_capabilities_for_assigned_custom_role`:465](../../../src/http/admin_route_tests/auth_roles.rs#L465) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-008](../rules/access.md#br-access-008) |

## TST-0129

[`src/http/admin_route_tests/batch_move_advanced.rs`](../../../src/http/admin_route_tests/batch_move_advanced.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::batch_move_advanced::production_map_batch_move_keeps_laminatsiya_alternatives_in_group`:4](../../../src/http/admin_route_tests/batch_move_advanced.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |
| [`http::admin_route_tests::batch_move_advanced::production_map_batch_move_is_all_or_nothing`:123](../../../src/http/admin_route_tests/batch_move_advanced.rs#L123) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-010](../rules/map.md#br-map-010) |
| [`http::admin_route_tests::batch_move_advanced::paused_order_transfer_route_moves_state_and_is_idempotent`:253](../../../src/http/admin_route_tests/batch_move_advanced.rs#L253) | o‘tdi [E04](../test-runs.md#e04) | [BR-MAP-011](../rules/map.md#br-map-011) |

## TST-0130

[`src/http/admin_route_tests/boyoqchi_returned_paint.rs`](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::boyoqchi_returned_paint::aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it`:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-001](../rules/paint.md#br-paint-001) · [BR-PAINT-004](../rules/paint.md#br-paint-004) |
| [`http::admin_route_tests::boyoqchi_returned_paint::image_only_report_waits_for_boyoqchi_and_completes_same_record_once`:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) | o‘tdi [E04](../test-runs.md#e04) | [BR-PAINT-001](../rules/paint.md#br-paint-001) · [BR-PAINT-003](../rules/paint.md#br-paint-003) · [BR-PAINT-004](../rules/paint.md#br-paint-004) |

## TST-0131

[`src/http/admin_route_tests/brigader_permissions.rs`](../../../src/http/admin_route_tests/brigader_permissions.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::brigader_permissions::brigader_personal_system_user_has_a_93_code_and_logs_in_to_its_own_role`:4](../../../src/http/admin_route_tests/brigader_permissions.rs#L4) | o‘tdi [E03](../test-runs.md#e03) | [BR-ACCESS-009](../rules/access.md#br-access-009) |
| [`http::admin_route_tests::brigader_permissions::brigader_reuses_admin_pages_order_creation_and_additional_settings`:55](../../../src/http/admin_route_tests/brigader_permissions.rs#L55) | o‘tdi [E03](../test-runs.md#e03) | [BR-ACCESS-003](../rules/access.md#br-access-003) |
| [`http::admin_route_tests::brigader_permissions::brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages`:147](../../../src/http/admin_route_tests/brigader_permissions.rs#L147) | o‘tdi [E03](../test-runs.md#e03) | [BR-ACCESS-001](../rules/access.md#br-access-001) · [BR-ACCESS-003](../rules/access.md#br-access-003) · [BR-ACCESS-007](../rules/access.md#br-access-007) |
| [`http::admin_route_tests::brigader_permissions::brigader_user_creation_assigns_staff_system_roles_and_safe_custom_roles`:215](../../../src/http/admin_route_tests/brigader_permissions.rs#L215) | o‘tdi [E03](../test-runs.md#e03) | [BR-ACCESS-008](../rules/access.md#br-access-008) |

## TST-0132

[`src/http/admin_route_tests/calculate_materials.rs`](../../../src/http/admin_route_tests/calculate_materials.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::calculate_materials::calculate_material_sequence_is_admin_only_and_validates_visible_ids`:4](../../../src/http/admin_route_tests/calculate_materials.rs#L4) | o‘tdi [E16](../test-runs.md#e16) | [BR-CALC-007](../rules/calc.md#br-calc-007) |

## TST-0133

[`src/http/admin_route_tests/combos.rs`](../../../src/http/admin_route_tests/combos.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::combos::combo_routes_reject_unauthorized_and_unassigned_tooling_readers`:5](../../../src/http/admin_route_tests/combos.rs#L5) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-007](../rules/plan.md#br-plan-007) |
| [`http::admin_route_tests::combos::combo_order_rejects_forged_primary_identity_before_hydration_without_writes`:30](../../../src/http/admin_route_tests/combos.rs#L30) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-008](../rules/plan.md#br-plan-008) |
| [`http::admin_route_tests::combos::combo_cannot_be_installed_through_map_only_update`:86](../../../src/http/admin_route_tests/combos.rs#L86) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-008](../rules/plan.md#br-plan-008) |
| [`http::admin_route_tests::combos::combo_order_waits_for_its_own_tooling_and_does_not_use_child_molds`:124](../../../src/http/admin_route_tests/combos.rs#L124) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-008](../rules/plan.md#br-plan-008) |
| [`http::admin_route_tests::combos::combo_create_requires_catalog_creation_as_well_as_production_permission`:230](../../../src/http/admin_route_tests/combos.rs#L230) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-006](../rules/plan.md#br-plan-006) |
| [`http::admin_route_tests::combos::combo_quick_template_rejects_forged_or_stale_reference_without_writes`:267](../../../src/http/admin_route_tests/combos.rs#L267) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-008](../rules/plan.md#br-plan-008) |

## TST-0134

[`src/http/admin_route_tests/completion_rejections.rs`](../../../src/http/admin_route_tests/completion_rejections.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::completion_rejections::admin_rejects_zero_output_completion_request_and_notifies_worker`:4](../../../src/http/admin_route_tests/completion_rejections.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-006](../rules/close.md#br-close-006) |

## TST-0135

[`src/http/admin_route_tests/completion_requests.rs`](../../../src/http/admin_route_tests/completion_requests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`http::admin_route_tests::completion_requests::queue_complete_without_output_creates_admin_completion_request`:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-005](../rules/close.md#br-close-005) |
| [`http::admin_route_tests::completion_requests::admin_approves_zero_output_completion_request_and_closes_order_with_issue_history`:246](../../../src/http/admin_route_tests/completion_requests.rs#L246) | o‘tdi [E04](../test-runs.md#e04) | [BR-CLOSE-006](../rules/close.md#br-close-006) |
