# Testlar · 04

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-03.md) · [Keyingi](test-05.md)

## TST-0082

[`src/db/postgres_combo/tests.rs`](../../../src/db/postgres_combo/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`combo_catalog_persists_revisions_and_runtime_guards`:38](../../../src/db/postgres_combo/tests.rs#L38) | ignore, ishlatilmadi | [BR-PLAN-006](../rules/plan.md#br-plan-006) |

## TST-0083

[`src/db/postgres_mini_order/order_edit/tests.rs`](../../../src/db/postgres_mini_order/order_edit/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_mini_order::order_edit::tests::order_edit_activity_reasons_identify_every_guarded_history`:152](../../../src/db/postgres_mini_order/order_edit/tests.rs#L152) | o‘tdi [E26](../test-runs.md#e26) | [BR-MAP-002](../rules/map.md#br-map-002) |
| [`order_edit_postgres_atomic_save_history_and_races`:267](../../../src/db/postgres_mini_order/order_edit/tests.rs#L267) | ignore, ishlatilmadi | [BR-MAP-002](../rules/map.md#br-map-002) · [BR-MAP-008](../rules/map.md#br-map-008) · [BR-RUN-003](../rules/run.md#br-run-003) |

## TST-0084

[`src/db/postgres_preparation/formula_live.rs`](../../../src/db/postgres_preparation/formula_live.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_preparation::formula_live::tests::resumes_only_the_owners_changed_products_and_resets_after_a_gap`:196](../../../src/db/postgres_preparation/formula_live.rs#L196) | o‘tdi [E06](../test-runs.md#e06) | [BR-FORMULA-001](../rules/formula.md#br-formula-001) |

## TST-0085

[`src/db/postgres_preparation/formula_live_postgres_tests.rs`](../../../src/db/postgres_preparation/formula_live_postgres_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`formula_library_commit_patches_both_lists_and_tracks_shared_recipe_orders`:27](../../../src/db/postgres_preparation/formula_live_postgres_tests.rs#L27) | ignore, ishlatilmadi | [BR-FORMULA-001](../rules/formula.md#br-formula-001) |

## TST-0086

[`src/db/postgres_preparation/history_tests.rs`](../../../src/db/postgres_preparation/history_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation_history_pages_scoped_movements_and_groups_transfer_receipts`:6](../../../src/db/postgres_preparation/history_tests.rs#L6) | DB bajarilmadi | [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PREP-016](../rules/prep.md#br-prep-016) |

## TST-0087

[`src/db/postgres_production_map/materials/rules_tests.rs`](../../../src/db/postgres_production_map/materials/rules_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_production_map::material_helpers::tests::new_assignment_requires_available_unreserved_stock`:4](../../../src/db/postgres_production_map/materials/rules_tests.rs#L4) | o‘tdi [E26](../test-runs.md#e26) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |
| [`db::postgres_production_map::material_helpers::tests::consumed_stock_cannot_follow_an_apparatus_transfer`:20](../../../src/db/postgres_production_map/materials/rules_tests.rs#L20) | o‘tdi [E26](../test-runs.md#e26) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`db::postgres_production_map::material_helpers::tests::apparatus_transfer_events_keep_old_and_new_canonical_ids`:40](../../../src/db/postgres_production_map/materials/rules_tests.rs#L40) | o‘tdi [E26](../test-runs.md#e26) | [BR-MAP-011](../rules/map.md#br-map-011) |
| [`db::postgres_production_map::material_helpers::tests::loaded_assignment_backfills_canonical_id_without_replacing_display_snapshot`:111](../../../src/db/postgres_production_map/materials/rules_tests.rs#L111) | o‘tdi [E26](../test-runs.md#e26) | [BR-MATERIAL-002](../rules/material.md#br-material-002) |

## TST-0088

[`src/db/postgres_production_map/order_control/helpers_tests.rs`](../../../src/db/postgres_production_map/order_control/helpers_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_production_map::order_control_helpers::tests::repeated_freeze_control_writes_are_idempotent`:20](../../../src/db/postgres_production_map/order_control/helpers_tests.rs#L20) | o‘tdi [E26](../test-runs.md#e26) | [BR-MAP-003](../rules/map.md#br-map-003) |

## TST-0089

[`src/db/postgres_production_map/order_control/postgres_tests.rs`](../../../src/db/postgres_production_map/order_control/postgres_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_early_close_is_atomic_durable_and_immutable`:7](../../../src/db/postgres_production_map/order_control/postgres_tests.rs#L7) | ignore, ishlatilmadi | [BR-MAP-005](../rules/map.md#br-map-005) |

## TST-0090

[`src/db/postgres_production_map/output_stats/tests.rs`](../../../src/db/postgres_production_map/output_stats/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`bobina_sale_output_stats_use_gross_as_net_only_for_saved_special_rolls`:126](../../../src/db/postgres_production_map/output_stats/tests.rs#L126) | ignore, ishlatilmadi | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`output_stats_postgres_contracts`:170](../../../src/db/postgres_production_map/output_stats/tests.rs#L170) | ignore, ishlatilmadi | [BR-HISTORY-002](../rules/history.md#br-history-002) |

## TST-0091

[`src/db/postgres_production_map/paddon/active.rs`](../../../src/db/postgres_production_map/paddon/active.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output`:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) | DB bajarilmadi | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |

## TST-0092

[`src/db/postgres_production_map/progress/correction_tests.rs`](../../../src/db/postgres_production_map/progress/correction_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`recorded_rezka_correction_updates_batch_and_reference_in_isolated_postgres`:10](../../../src/db/postgres_production_map/progress/correction_tests.rs#L10) | DB bajarilmadi | [BR-QR-003](../rules/qr.md#br-qr-003) |

## TST-0093

[`src/db/postgres_production_map/qolip/alternative_sets_tests.rs`](../../../src/db/postgres_production_map/qolip/alternative_sets_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`qolip_alternative_sets_database_rejects_reusing_a_set_across_warehouse_owners`:221](../../../src/db/postgres_production_map/qolip/alternative_sets_tests.rs#L221) | ignore, ishlatilmadi | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) |

## TST-0094

[`src/db/postgres_production_map/qolip/automatic_start_tests.rs`](../../../src/db/postgres_production_map/qolip/automatic_start_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`automatic_fingerprint_and_common_product_binding_are_rechecked_at_commit`:10](../../../src/db/postgres_production_map/qolip/automatic_start_tests.rs#L10) | ignore, ishlatilmadi | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) |

## TST-0095

[`src/db/postgres_production_map/queue/helpers_tests.rs`](../../../src/db/postgres_production_map/queue/helpers_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_production_map::queue_helpers::tests::queue_event_replay_requires_original_stage_and_payload`:14](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L14) | o‘tdi [E26](../test-runs.md#e26) | [BR-RUN-008](../rules/run.md#br-run-008) |
| [`db::postgres_production_map::queue_helpers::tests::merge_write_rejects_a_stale_current_input`:72](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L72) | o‘tdi [E26](../test-runs.md#e26) | [BR-RUN-005](../rules/run.md#br-run-005) |

## TST-0096

[`src/db/postgres_production_map/realtime_tests.rs`](../../../src/db/postgres_production_map/realtime_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_production_map::realtime::tests::typed_notifications_retain_identity_until_publication`:12](../../../src/db/postgres_production_map/realtime_tests.rs#L12) | o‘tdi [E26](../test-runs.md#e26) | [BR-SYNC-006](../rules/sync.md#br-sync-006) |

## TST-0097

[`src/db/postgres_production_map/sequence_move.rs`](../../../src/db/postgres_production_map/sequence_move.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_production_map::sequence_move::notification_tests::oversized_events_fall_back_and_receipt_only_moves_remain_silent`:252](../../../src/db/postgres_production_map/sequence_move.rs#L252) | o‘tdi [E26](../test-runs.md#e26) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) |

## TST-0098

[`src/db/postgres_production_map/transfer/tests.rs`](../../../src/db/postgres_production_map/transfer/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_requeued_transfer_rechecks_session_and_preserves_pending`:119](../../../src/db/postgres_production_map/transfer/tests.rs#L119) | DB bajarilmadi | [BR-MAP-011](../rules/map.md#br-map-011) |

## TST-0099

[`src/db/postgres_production_map/waste.rs`](../../../src/db/postgres_production_map/waste.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_production_map::waste::tests::a_rezka_total_covers_the_categories_and_category_only_reports_are_counted`:102](../../../src/db/postgres_production_map/waste.rs#L102) | o‘tdi [E27](../test-runs.md#e27) | [BR-WASTE-005](../rules/waste.md#br-waste-005) |

## TST-0100

[`src/db/postgres_production_map/wip_route_tests.rs`](../../../src/db/postgres_production_map/wip_route_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_flexo_lak_confirms_only_current_rolls_once`:239](../../../src/db/postgres_production_map/wip_route_tests.rs#L239) | DB bajarilmadi | [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) |

## TST-0101

[`src/db/postgres_qolip/paddons/tests.rs`](../../../src/db/postgres_qolip/paddons/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots`:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135) | ignore, ishlatilmadi | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`postgres_standalone_archive_is_atomic_and_reversible`:305](../../../src/db/postgres_qolip/paddons/tests.rs#L305) | ignore, ishlatilmadi | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`postgres_concurrent_paddon_membership_and_idempotent_creation`:386](../../../src/db/postgres_qolip/paddons/tests.rs#L386) | ignore, ishlatilmadi | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`postgres_delete_only_empty_paddons_and_preserve_history`:455](../../../src/db/postgres_qolip/paddons/tests.rs#L455) | ignore, ishlatilmadi | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |

## TST-0102

[`src/db/postgres_qolip/reworks_tests.rs`](../../../src/db/postgres_qolip/reworks_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_rework_full_migrations_runtime_role_lifecycle_and_identity_guards`:124](../../../src/db/postgres_qolip/reworks_tests.rs#L124) | ignore, ishlatilmadi | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |

## TST-0103

[`src/db/postgres_raw_material_split.rs`](../../../src/db/postgres_raw_material_split.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`db::postgres_raw_material_split::preparation_rezka_tests::dedicated_preparation_rezka_checks_assigned_stage_and_current_width`:694](../../../src/db/postgres_raw_material_split.rs#L694) | o‘tdi [E24](../test-runs.md#e24) | [BR-SPLIT-003](../rules/split.md#br-split-003) |

## TST-0104

[`src/db/postgres_waste_bins/tests.rs`](../../../src/db/postgres_waste_bins/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`waste_bin_lifecycle`:24](../../../src/db/postgres_waste_bins/tests.rs#L24) | DB bajarilmadi | [BR-WASTE-004](../rules/waste.md#br-waste-004) · [BR-WASTE-005](../rules/waste.md#br-waste-005) · [BR-WASTE-006](../rules/waste.md#br-waste-006) · [BR-WASTE-007](../rules/waste.md#br-waste-007) |

## TST-0105

[`src/db/tests/admin_item.rs`](../../../src/db/tests/admin_item.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_admin_item_update_preserves_details_and_live_references`:94](../../../src/db/tests/admin_item.rs#L94) | DB bajarilmadi | [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) |
| [`postgres_admin_item_create_and_delete_safety_guards`:567](../../../src/db/tests/admin_item.rs#L567) | DB bajarilmadi | [BR-CATALOG-005](../rules/catalog.md#br-catalog-005) |

## TST-0106

[`src/db/tests/bosma_astatka.rs`](../../../src/db/tests/bosma_astatka.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`bosma_astatka_postgres_roundtrip_without_production_output`:6](../../../src/db/tests/bosma_astatka.rs#L6) | DB bajarilmadi | [BR-HISTORY-009](../rules/history.md#br-history-009) |

## TST-0107

[`src/db/tests/calculate_order.rs`](../../../src/db/tests/calculate_order.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_calculate_reuse_follows_item_rename_and_recovers_only_linked_orders`:8](../../../src/db/tests/calculate_order.rs#L8) | DB bajarilmadi | [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) · [BR-PLAN-001](../rules/plan.md#br-plan-001) |

## TST-0108

[`src/db/tests/inventory_movements.rs`](../../../src/db/tests/inventory_movements.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`postgres_material_relocations_return_committed_assets_and_replay_safely`:114](../../../src/db/tests/inventory_movements.rs#L114) | DB bajarilmadi | [BR-STOCK-002](../rules/stock.md#br-stock-002) |
| [`postgres_inventory_transfer_preserves_six_decimal_quantity_end_to_end`:360](../../../src/db/tests/inventory_movements.rs#L360) | DB bajarilmadi | [BR-STOCK-006](../rules/stock.md#br-stock-006) |
