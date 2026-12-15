# Testlar · 01

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Keyingi](test-02.md)

## TST-0001

[`crates/mini_rs_gscale_domain/src/service_tests.rs`](../../../crates/mini_rs_gscale_domain/src/service_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`service::service_tests::driver_first_starts_draft_before_slow_driver_finishes_and_submits_after_print_success`:153](../../../crates/mini_rs_gscale_domain/src/service_tests.rs#L153) | o‘tdi [E25](../test-runs.md#e25) | [BR-BATCH-007](../rules/batch.md#br-batch-007) |

## TST-0002

[`src/app_tests.rs`](../../../src/app_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`app::tests::app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured`:221](../../../src/app_tests.rs#L221) | o‘tdi [E24](../test-runs.md#e24) | [BR-SPLIT-007](../rules/split.md#br-split-007) |

## TST-0003

[`src/core/admin/item_customer_policy.rs`](../../../src/core/admin/item_customer_policy.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::admin::item_customer_policy::tests::cycles_stop_without_classifying_the_group`:98](../../../src/core/admin/item_customer_policy.rs#L98) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) |

## TST-0004

[`src/core/admin/service/mutations/tests.rs`](../../../src/core/admin/service/mutations/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::admin::service::mutations::tests::finished_goods_item_is_assigned_to_customer_on_create`:38](../../../src/core/admin/service/mutations/tests.rs#L38) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) |
| [`core::admin::service::mutations::tests::finished_goods_code_retries_a_collision_and_preserves_customer_assignment`:88](../../../src/core/admin/service/mutations/tests.rs#L88) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) |
| [`core::admin::service::mutations::tests::automatic_finished_goods_code_requires_name_and_other_groups_require_code`:138](../../../src/core/admin/service/mutations/tests.rs#L138) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) |
| [`core::admin::service::mutations::tests::nested_finished_goods_group_requires_customer_and_uses_same_detail_rule`:162](../../../src/core/admin/service/mutations/tests.rs#L162) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) |
| [`core::admin::service::mutations::tests::last_finished_goods_customer_cannot_be_unassigned`:214](../../../src/core/admin/service/mutations/tests.rs#L214) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) |
| [`core::admin::service::mutations::tests::customerless_items_cannot_be_reclassified_as_finished_goods`:263](../../../src/core/admin/service/mutations/tests.rs#L263) | o‘tdi [E20](../test-runs.md#e20) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) · [BR-CATALOG-007](../rules/catalog.md#br-catalog-007) |

## TST-0005

[`src/core/admin/service/session_security_tests.rs`](../../../src/core/admin/service/session_security_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::admin::service::session_security::tests::blocked_account_rejects_cached_token_and_capabilities_without_deadlock`:69](../../../src/core/admin/service/session_security_tests.rs#L69) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-015](../rules/access.md#br-access-015) |
| [`core::admin::service::session_security::tests::blocking_revokes_every_role_and_unblocking_does_not_restore_tokens`:100](../../../src/core/admin/service/session_security_tests.rs#L100) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-015](../rules/access.md#br-access-015) · [BR-ACCESS-016](../rules/access.md#br-access-016) |
| [`core::admin::service::session_security::tests::changing_access_code_revokes_old_tokens`:142](../../../src/core/admin/service/session_security_tests.rs#L142) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-015](../rules/access.md#br-access-015) |
| [`core::admin::service::session_security::tests::unavailable_access_store_fails_closed_for_cached_sessions`:186](../../../src/core/admin/service/session_security_tests.rs#L186) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-015](../rules/access.md#br-access-015) |

## TST-0006

[`src/core/apparatus_standard/service/tests.rs`](../../../src/core/apparatus_standard/service/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::apparatus_standard::service::tests::worker_material_permission_patch_preserves_other_apparatus_policies`:225](../../../src/core/apparatus_standard/service/tests.rs#L225) | o‘tdi [E18](../test-runs.md#e18) | [BR-MATERIAL-009](../rules/material.md#br-material-009) |

## TST-0007

[`src/core/auth/service_tests.rs`](../../../src/core/auth/service_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::auth::service_tests::raw_material_split_role_login_is_independent_and_blocked_users_are_denied`:38](../../../src/core/auth/service_tests.rs#L38) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-013](../rules/access.md#br-access-013) |
| [`core::auth::service_tests::aparatchi_login_accepts_worker_phone_and_code`:604](../../../src/core/auth/service_tests.rs#L604) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-013](../rules/access.md#br-access-013) |
| [`core::auth::service_tests::brigader_login_uses_its_numeric_passport_prefix_and_rejects_blocked_or_removed_accounts`:856](../../../src/core/auth/service_tests.rs#L856) | o‘tdi [E21](../test-runs.md#e21) | [BR-ACCESS-013](../rules/access.md#br-access-013) |

## TST-0008

[`src/core/authz_tests.rs`](../../../src/core/authz_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::authz::tests::raw_material_split_role_has_only_its_independent_workspace_capability`:6](../../../src/core/authz_tests.rs#L6) | o‘tdi [E17](../test-runs.md#e17) | [BR-SPLIT-001](../rules/split.md#br-split-001) |
| [`core::authz::tests::aparatchi_system_role_assigns_to_customer_principal`:32](../../../src/core/authz_tests.rs#L32) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-008](../rules/access.md#br-access-008) |
| [`core::authz::tests::aparatchi_system_role_assigns_to_aparatchi_principal`:67](../../../src/core/authz_tests.rs#L67) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-008](../rules/access.md#br-access-008) |
| [`core::authz::tests::qolipchi_system_role_has_qolip_capability`:124](../../../src/core/authz_tests.rs#L124) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-001](../rules/access.md#br-access-001) |
| [`core::authz::tests::material_taminotchi_system_role_has_raw_material_and_gscale_capabilities`:140](../../../src/core/authz_tests.rs#L140) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-001](../rules/access.md#br-access-001) · [BR-ACCESS-012](../rules/access.md#br-access-012) |
| [`core::authz::tests::material_taminotchi_assignment_keeps_item_group_scope`:169](../../../src/core/authz_tests.rs#L169) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-012](../rules/access.md#br-access-012) |
| [`core::authz::tests::material_taminotchi_assignment_requires_item_group_scope`:192](../../../src/core/authz_tests.rs#L192) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-ACCESS-012](../rules/access.md#br-access-012) |
| [`core::authz::tests::core_system_role_rejects_wrong_principal_role`:209](../../../src/core/authz_tests.rs#L209) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-008](../rules/access.md#br-access-008) |
| [`core::authz::tests::sales_manager_system_role_has_only_sales_planning_and_catalog_capabilities`:226](../../../src/core/authz_tests.rs#L226) | o‘tdi [E17](../test-runs.md#e17) | [BR-ACCESS-001](../rules/access.md#br-access-001) |

## TST-0009

[`src/core/calculate_materials_parts/part_02.rs`](../../../src/core/calculate_materials_parts/part_02.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::calculate_materials::tests::sequence_keeps_hidden_materials_fixed_and_survives_edits`:7](../../../src/core/calculate_materials_parts/part_02.rs#L7) | o‘tdi [E17](../test-runs.md#e17) | [BR-CALC-007](../rules/calc.md#br-calc-007) |
| [`core::calculate_materials::tests::normalizes_density_and_sorts_material_variants`:91](../../../src/core/calculate_materials_parts/part_02.rs#L91) | o‘tdi [E17](../test-runs.md#e17) | [BR-CALC-006](../rules/calc.md#br-calc-006) |
| [`core::calculate_materials::tests::allows_density_only_material_without_micron_variants`:119](../../../src/core/calculate_materials_parts/part_02.rs#L119) | o‘tdi [E17](../test-runs.md#e17) | [BR-CALC-006](../rules/calc.md#br-calc-006) |

## TST-0010

[`src/core/calculate_orders_tests.rs`](../../../src/core/calculate_orders_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::calculate_orders::tests::print_val_size_must_be_finite_and_positive`:44](../../../src/core/calculate_orders_tests.rs#L44) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-002](../rules/plan.md#br-plan-002) |
| [`core::calculate_orders::tests::rejects_partially_filled_optional_layer`:58](../../../src/core/calculate_orders_tests.rs#L58) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-002](../rules/plan.md#br-plan-002) |

## TST-0011

[`src/core/combo/tests.rs`](../../../src/core/combo/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::combo::tests::layout_identity_ignores_quantities_notes_and_transient_row_ids`:45](../../../src/core/combo/tests.rs#L45) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-006](../rules/plan.md#br-plan-006) |
| [`core::combo::tests::layout_identity_tracks_order_dimensions_customer_recipe_and_artwork`:60](../../../src/core/combo/tests.rs#L60) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-006](../rules/plan.md#br-plan-006) |

## TST-0012

[`src/core/factory_locations_parts/part_02.rs`](../../../src/core/factory_locations_parts/part_02.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::factory_locations::tests::renaming_apparatus_display_name_does_not_change_placement_id`:87](../../../src/core/factory_locations_parts/part_02.rs#L87) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-010](../rules/machine.md#br-machine-010) |
| [`core::factory_locations::tests::retired_apparatus_cannot_receive_new_placement`:188](../../../src/core/factory_locations_parts/part_02.rs#L188) | o‘tdi [E17](../test-runs.md#e17) | [BR-MACHINE-010](../rules/machine.md#br-machine-010) |

## TST-0013

[`src/core/formula/runtime_mix.rs`](../../../src/core/formula/runtime_mix.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::formula::runtime_mix::tests::runtime_mix_weights_each_layer_by_its_own_measured_length`:132](../../../src/core/formula/runtime_mix.rs#L132) | o‘tdi [E24](../test-runs.md#e24) | [BR-CALC-003](../rules/calc.md#br-calc-003) |
| [`core::formula::runtime_mix::tests::runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan`:188](../../../src/core/formula/runtime_mix.rs#L188) | o‘tdi [E24](../test-runs.md#e24) | [BR-CALC-003](../rules/calc.md#br-calc-003) |

## TST-0014

[`src/core/formula_tests.rs`](../../../src/core/formula_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::formula_tests::calculates_formula_with_waste_and_rounding`:8](../../../src/core/formula_tests.rs#L8) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-002](../rules/calc.md#br-calc-002) |
| [`core::formula_tests::calculates_rubber_size_from_width`:93](../../../src/core/formula_tests.rs#L93) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-002](../rules/calc.md#br-calc-002) |
| [`core::formula_tests::calculates_min_mold_size_at_least_50mm_above_rubber_size`:112](../../../src/core/formula_tests.rs#L112) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-002](../rules/calc.md#br-calc-002) |
| [`core::formula_tests::scanned_roll_auto_selects_matching_layer_alternative`:233](../../../src/core/formula_tests.rs#L233) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-003](../rules/calc.md#br-calc-003) |
| [`core::formula_tests::calculates_user_example_with_physical_gsm_and_yield_waste`:340](../../../src/core/formula_tests.rs#L340) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-002](../rules/calc.md#br-calc-002) |
| [`core::formula_tests::rejects_waste_percent_that_cannot_be_a_yield`:363](../../../src/core/formula_tests.rs#L363) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-002](../rules/calc.md#br-calc-002) |
| [`core::formula_tests::mixed_scans_preserve_the_layer_plan_and_resolve_other_layers`:431](../../../src/core/formula_tests.rs#L431) | o‘tdi [E03](../test-runs.md#e03) | [BR-CALC-003](../rules/calc.md#br-calc-003) |

## TST-0015

[`src/core/inventory_movements_inline_tests.rs`](../../../src/core/inventory_movements_inline_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::inventory_movements::tests::raw_material_state_placements_return_only_requested_state_assets`:29](../../../src/core/inventory_movements_inline_tests.rs#L29) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-001](../rules/stock.md#br-stock-001) |
| [`core::inventory_movements::tests::state_relocation_blocks_transfer_until_asset_returns_to_warehouse`:116](../../../src/core/inventory_movements_inline_tests.rs#L116) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-003](../rules/stock.md#br-stock-003) · [BR-STOCK-004](../rules/stock.md#br-stock-004) |
| [`core::inventory_movements::tests::transfer_rejects_same_warehouse_id_case_insensitively`:249](../../../src/core/inventory_movements_inline_tests.rs#L249) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-004](../rules/stock.md#br-stock-004) |
| [`core::inventory_movements::tests::batch_relocation_is_atomic_when_an_asset_is_unavailable`:279](../../../src/core/inventory_movements_inline_tests.rs#L279) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-002](../rules/stock.md#br-stock-002) |
| [`core::inventory_movements::tests::batch_return_sends_each_state_asset_to_its_custody_warehouse`:387](../../../src/core/inventory_movements_inline_tests.rs#L387) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-003](../rules/stock.md#br-stock-003) |
| [`core::inventory_movements::tests::relocation_cannot_change_custody_warehouse`:487](../../../src/core/inventory_movements_inline_tests.rs#L487) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-002](../rules/stock.md#br-stock-002) |
| [`core::inventory_movements::tests::bilateral_transfer_preserves_total_quantity_and_requires_both_sides`:541](../../../src/core/inventory_movements_inline_tests.rs#L541) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-006](../rules/stock.md#br-stock-006) |
| [`core::inventory_movements::tests::transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost`:658](../../../src/core/inventory_movements_inline_tests.rs#L658) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-006](../rules/stock.md#br-stock-006) |
| [`core::inventory_movements::tests::transfer_between_warehouses_assigned_to_same_actor_completes_immediately`:813](../../../src/core/inventory_movements_inline_tests.rs#L813) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-005](../rules/stock.md#br-stock-005) |
| [`core::inventory_movements::tests::rejected_transfer_releases_asset_and_action_keys_are_operation_scoped`:900](../../../src/core/inventory_movements_inline_tests.rs#L900) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-007](../rules/stock.md#br-stock-007) |

## TST-0016

[`src/core/inventory_movements_parts/inventory_list_metadata_tests.rs`](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::inventory_movements::inventory_list_metadata_tests::inventory_list_metadata_denies_other_roles_and_unknown_repository_state`:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-001](../rules/stock.md#br-stock-001) |
| [`core::inventory_movements::inventory_list_metadata_tests::inventory_list_metadata_is_opt_in`:50](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L50) | o‘tdi [E16](../test-runs.md#e16) | [BR-STOCK-001](../rules/stock.md#br-stock-001) |

## TST-0017

[`src/core/order_layout/tests.rs`](../../../src/core/order_layout/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::order_layout::tests::multi_product_width_adds_edge_only_once_and_preserves_order`:24](../../../src/core/order_layout/tests.rs#L24) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-005](../rules/plan.md#br-plan-005) |
| [`core::order_layout::tests::multi_product_groups_use_real_widths`:52](../../../src/core/order_layout/tests.rs#L52) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-005](../rules/plan.md#br-plan-005) |
| [`core::order_layout::tests::multi_product_rejects_invalid_or_duplicate_rows_but_allows_repeated_sku`:64](../../../src/core/order_layout/tests.rs#L64) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-005](../rules/plan.md#br-plan-005) |
| [`core::order_layout::tests::multi_product_template_roundtrip_keeps_layout_dimensions`:82](../../../src/core/order_layout/tests.rs#L82) | o‘tdi [E18](../test-runs.md#e18) | [BR-PLAN-005](../rules/plan.md#br-plan-005) |

## TST-0018

[`src/core/pending_orders.rs`](../../../src/core/pending_orders.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::pending_orders::tests::pending_order_requires_valid_frame_dimensions_and_identity`:135](../../../src/core/pending_orders.rs#L135) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-014](../rules/map.md#br-map-014) |
| [`core::pending_orders::tests::pending_completion_preserves_identity_and_accepts_normal_editor_values`:155](../../../src/core/pending_orders.rs#L155) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-015](../rules/map.md#br-map-015) |
| [`core::pending_orders::tests::pending_flexo_accepts_custom_allowance_and_rejects_invalid_values`:202](../../../src/core/pending_orders.rs#L202) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-014](../rules/map.md#br-map-014) |
| [`core::pending_orders::tests::pending_completion_allows_replacing_or_clearing_the_prefilled_image`:216](../../../src/core/pending_orders.rs#L216) | o‘tdi [E23](../test-runs.md#e23) | [BR-MAP-007](../rules/map.md#br-map-007) |

## TST-0019

[`src/core/preparation_parts/apparatus_settings.rs`](../../../src/core/preparation_parts/apparatus_settings.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::preparation::apparatus_settings::tests::preparation_variant_limit_accepts_zero_and_rejects_negative_values`:116](../../../src/core/preparation_parts/apparatus_settings.rs#L116) | o‘tdi [E04](../test-runs.md#e04) | [BR-PREP-003](../rules/prep.md#br-prep-003) |

## TST-0020

[`src/core/preparation_parts/cutting_work.rs`](../../../src/core/preparation_parts/cutting_work.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::preparation::cutting_work::tests::rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine`:546](../../../src/core/preparation_parts/cutting_work.rs#L546) | o‘tdi [E04](../test-runs.md#e04) | [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-CUT-012](../rules/cut.md#br-cut-012) |
| [`core::preparation::cutting_work::tests::bluetooth_print_requires_one_roll_and_supported_printer`:588](../../../src/core/preparation_parts/cutting_work.rs#L588) | o‘tdi [E04](../test-runs.md#e04) | [BR-CUT-009](../rules/cut.md#br-cut-009) |
| [`core::preparation::cutting_work::tests::roll_reports_require_measurements_and_valid_order_ids`:616](../../../src/core/preparation_parts/cutting_work.rs#L616) | o‘tdi [E04](../test-runs.md#e04) | [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-CUT-008](../rules/cut.md#br-cut-008) |

## TST-0021

[`src/core/preparation_tests.rs`](../../../src/core/preparation_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::preparation::tests::preparation_material_responsibility_keys_are_trimmed_and_bounded`:3](../../../src/core/preparation_tests.rs#L3) | o‘tdi [E04](../test-runs.md#e04) | [BR-PREP-001](../rules/prep.md#br-prep-001) |
| [`core::preparation::tests::preparation_decimal_and_rounding_are_exact`:23](../../../src/core/preparation_tests.rs#L23) | o‘tdi [E04](../test-runs.md#e04) | [BR-PREP-014](../rules/prep.md#br-prep-014) |
| [`core::preparation::tests::preparation_child_warehouse_names_are_validated`:47](../../../src/core/preparation_tests.rs#L47) | o‘tdi [E04](../test-runs.md#e04) | [BR-PREP-010](../rules/prep.md#br-prep-010) |
| [`core::preparation::tests::preparation_recipe_rejects_duplicate_and_invalid_percent`:66](../../../src/core/preparation_tests.rs#L66) | o‘tdi [E04](../test-runs.md#e04) | [BR-PREP-014](../rules/prep.md#br-prep-014) |
| [`core::preparation::tests::preparation_formula_sorts_alphabetically_and_validates`:84](../../../src/core/preparation_tests.rs#L84) | o‘tdi [E04](../test-runs.md#e04) | [BR-FORMULA-002](../rules/formula.md#br-formula-002) |

## TST-0022

[`src/core/production_map/capacity/tests.rs`](../../../src/core/production_map/capacity/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::tests::capacity::scheduler_respects_setup_cleanup_finite_capacity_and_idempotency`:348](../../../src/core/production_map/capacity/tests.rs#L348) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-007](../rules/queue.md#br-queue-007) |
| [`core::production_map::tests::capacity::active_unscheduled_execution_blocks_capacity_until_pause`:502](../../../src/core/production_map/capacity/tests.rs#L502) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-006](../rules/queue.md#br-queue-006) |
| [`core::production_map::tests::capacity::queue_start_rejects_an_apparatus_during_active_downtime`:587](../../../src/core/production_map/capacity/tests.rs#L587) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-006](../rules/queue.md#br-queue-006) |
| [`core::production_map::tests::capacity::scheduler_allows_parallel_reservations_when_capacity_is_unlimited`:620](../../../src/core/production_map/capacity/tests.rs#L620) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-007](../rules/queue.md#br-queue-007) |
| [`core::production_map::tests::capacity::scheduler_selects_the_earliest_compatible_alternative_apparatus`:659](../../../src/core/production_map/capacity/tests.rs#L659) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-007](../rules/queue.md#br-queue-007) |
| [`core::production_map::tests::capacity::scheduler_rejects_an_apparatus_outside_the_order_route`:714](../../../src/core/production_map/capacity/tests.rs#L714) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-007](../rules/queue.md#br-queue-007) |
| [`core::production_map::tests::capacity::cancelled_reservation_releases_capacity`:774](../../../src/core/production_map/capacity/tests.rs#L774) | o‘tdi [E04](../test-runs.md#e04) | [BR-QUEUE-008](../rules/queue.md#br-queue-008) |

## TST-0023

[`src/core/production_map/layer_remainder_tests.rs`](../../../src/core/production_map/layer_remainder_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::layer_remainder::tests::physical_roll_binding_survives_history_and_rejects_a_stale_roll_id`:101](../../../src/core/production_map/layer_remainder_tests.rs#L101) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-006](../rules/wip.md#br-wip-006) |
| [`core::production_map::layer_remainder::tests::opening_wip_uses_the_existing_wip_kg_field_and_label_switch`:174](../../../src/core/production_map/layer_remainder_tests.rs#L174) | o‘tdi [E04](../test-runs.md#e04) | [BR-WIP-006](../rules/wip.md#br-wip-006) |

## TST-0024

[`src/core/production_map/output_stats/tests.rs`](../../../src/core/production_map/output_stats/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::output_stats::tests::local_midnight_and_monday_boundaries_are_exclusive`:21](../../../src/core/production_map/output_stats/tests.rs#L21) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`core::production_map::output_stats::tests::spring_gap_and_fall_repetition_preserve_real_hour_offsets`:46](../../../src/core/production_map/output_stats/tests.rs#L46) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`core::production_map::output_stats::tests::day_and_week_use_calendar_duration_through_dst`:69](../../../src/core/production_map/output_stats/tests.rs#L69) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`core::production_map::output_stats::tests::half_hour_shifts_and_skipped_dates_have_no_gaps_or_overlap`:91](../../../src/core/production_map/output_stats/tests.rs#L91) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |
| [`core::production_map::output_stats::tests::partial_and_future_buckets_are_explicit`:123](../../../src/core/production_map/output_stats/tests.rs#L123) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-002](../rules/history.md#br-history-002) |

## TST-0025

[`src/core/production_map/paddon/service.rs`](../../../src/core/production_map/paddon/service.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::service_paddon::tests::batch_ids_trim_and_deduplicate`:346](../../../src/core/production_map/paddon/service.rs#L346) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) |
| [`core::production_map::service_paddon::tests::batch_ids_reject_empty_and_oversized_inputs`:360](../../../src/core/production_map/paddon/service.rs#L360) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) |

## TST-0026

[`src/core/production_map/paddon/weights.rs`](../../../src/core/production_map/paddon/weights.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::paddon_weights::tests::explicit_measured_gross_is_distinct_from_finished_goods`:108](../../../src/core/production_map/paddon/weights.rs#L108) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`core::production_map::paddon_weights::tests::bobina_validation_uses_stored_precision_and_preserves_unknowns`:115](../../../src/core/production_map/paddon/weights.rs#L115) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`core::production_map::paddon_weights::tests::correction_bobina_validation_uses_resulting_measured_gross`:134](../../../src/core/production_map/paddon/weights.rs#L134) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`core::production_map::paddon_weights::tests::missing_gross_or_core_is_unknown_independently`:157](../../../src/core/production_map/paddon/weights.rs#L157) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |
| [`core::production_map::paddon_weights::tests::sold_bobina_counts_in_net_even_when_its_weight_is_unknown`:167](../../../src/core/production_map/paddon/weights.rs#L167) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |
| [`core::production_map::paddon_weights::tests::empty_is_zero_and_duplicate_members_are_counted_once`:180](../../../src/core/production_map/paddon/weights.rs#L180) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |
| [`core::production_map::paddon_weights::tests::partial_pallet_does_not_report_a_partial_sum_as_total`:189](../../../src/core/production_map/paddon/weights.rs#L189) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |
| [`core::production_map::paddon_weights::tests::six_decimal_sum_has_no_binary_noise`:200](../../../src/core/production_map/paddon/weights.rs#L200) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`core::production_map::paddon_weights::tests::invalid_weights_and_core_larger_than_gross_are_unknown`:215](../../../src/core/production_map/paddon/weights.rs#L215) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`core::production_map::paddon_weights::tests::audit_compares_stored_precision_and_only_kg`:223](../../../src/core/production_map/paddon/weights.rs#L223) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |
| [`core::production_map::paddon_weights::tests::actual_kg_correction_synchronizes_gross_and_metadata_preserves_it`:242](../../../src/core/production_map/paddon/weights.rs#L242) | o‘tdi [E04](../test-runs.md#e04) | [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`core::production_map::paddon_weights::tests::gross_zero_and_sub_micro_measurements_are_unknown`:264](../../../src/core/production_map/paddon/weights.rs#L264) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`core::production_map::paddon_weights::tests::removed_correction_is_unknown_and_zero_core_is_known`:276](../../../src/core/production_map/paddon/weights.rs#L276) | o‘tdi [E04](../test-runs.md#e04) | [BR-CALC-001](../rules/calc.md#br-calc-001) · [BR-QR-003](../rules/qr.md#br-qr-003) |
| [`core::production_map::paddon_weights::tests::overflowing_sums_are_unknown`:286](../../../src/core/production_map/paddon/weights.rs#L286) | o‘tdi [E04](../test-runs.md#e04) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |

## TST-0027

[`src/core/production_map/participants.rs`](../../../src/core/production_map/participants.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`core::production_map::participants::tests::stage_participants_distinguishes_starter_handoff_and_current_work`:217](../../../src/core/production_map/participants.rs#L217) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-003](../rules/history.md#br-history-003) |
| [`core::production_map::participants::tests::stage_participants_only_include_legacy_records_when_machine_is_unambiguous`:252](../../../src/core/production_map/participants.rs#L252) | o‘tdi [E04](../test-runs.md#e04) | [BR-HISTORY-003](../rules/history.md#br-history-003) |
