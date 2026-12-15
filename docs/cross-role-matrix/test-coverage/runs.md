# Bajarilgan testlar va isbot doirasi

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Test natijasi bilan ssenariy soni alohida hisoblangan. ERP tanlovida 682 ta test o‘tdi, 1 ta noyob xato takrorlandi, 1 ta CPU tajribasi ignored. V2 da 852 ta test o‘tdi. Quyida har bir tanlov uchun qayta bajarish parametrlari va [ID → assert ro‘yxati](assertions.csv) bor. Bir funksiya bir nechta assert va holatga xizmat qilishi mumkin.

ERP testlarida xotiradagi servis, router va test fixturelari ishlatildi. Ba’zi mavjud testlar ichki loopback HTTP yoki WebSocket transportini vaqtincha ochadi. ERP ishchi serveri, ilova sessiyasi, real PostgreSQL va foydalanuvchi ma’lumotlari ishlatilmadi. V2 da flutter test, mock HTTP va mahalliy fixturelar ishlatildi. Printer yoki tarozi bilan jismoniy amal bo‘lmadi.

## ERP

| To‘plam | Kesim | O‘tdi | Yiqildi | Ignored | Aniq ID bog‘lanishi |
|---|---|---|---|---|---|
| E00 | Temporary Pause va ustuvorlik | 17 | 0 | 0 | 6 |
| E01 | Production Map, navbat siyosati, mobil router | 267 | 0 | 0 | 22 |
| E02 | Cut chiqindisi, Freeze, worker oynasi, bootstrap | 85 | 1 | 1 | 9 |
| E03 | Master, approval, legacy Pause | 10 | 0 | 0 | 13 |
| E04 | Qoldiq va asl ishlab chiqaruvchi | 6 | 0 | 0 | 0 |
| E05 | Qirqim, tayyorlov, signal | 23 | 0 | 0 | 4 |
| E06 | Material, RPS va ta’minot | 61 | 0 | 0 | 29 |
| E07 | Bo‘yoq, so‘rov va qolip | 27 | 0 | 0 | 13 |
| E08 | Metallash, faol paddon, quti parametrlari | 12 | 0 | 0 | 4 |
| E09 | Fizik qolip va checkout | 35 | 0 | 0 | 10 |
| E10 | Cut paddoni, tanlov va ko‘rinish | 26 | 0 | 0 | 36 |
| E11 | Omborga QR kirimi | 5 | 0 | 0 | 2 |
| E12 | O‘quv rejimi | 14 | 0 | 0 | 0 |
| E13 | Vazn va bobina | 14 | 0 | 0 | 0 |
| E14 | Laminatsiya sozlamasi | 1 | 0 | 0 | 2 |
| E15 | Inventar, transfer, stock | 35 | 0 | 0 | 26 |
| E16 | Queue commit va invalidation | 4 | 0 | 0 | 1 |
| E17 | Bosma, laminatsiya va formula | 33 | 0 | 0 | 10 |
| E18 | Live deltalari va savdo chegarasi | 7 | 0 | 0 | 5 |
| Jami | Qayta urinishlar takror sanalmagan | 682 | 1 | 1 | — |

### E02R

[CR-DETAIL-003](../operations/02-bosqich.md#cr-detail-003) · Birinchi va yakka takror natijalari bir xil. O‘z apparati va show_all o‘chiq bo‘lgan oldingi assertlar shu funksiyada 301-qatordan oldin o‘tgan. Undan keyingi tekshiruvlarga amalda natija berilmadi. [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:301](../../../tests/worker_queue_window/worker_list.rs#L301) · [`show_all_worker_apparatus` · app.rs:160](../../../src/app.rs#L160) · [`read_detail` · worker_snapshot.rs:269](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L269)

```text
tests/worker_queue_window/worker_list.rs:301
assertion left == right failed: {"error":"forbidden"}
  left: 403
 right: 200
```

### E09

Birinchi urinishda 34 ta test o‘tdi, bittasi hisoblash uchun SQLite fixture yaratishda to‘xtadi. Xabar `calculate order sqlite store unavailable: store failed`. Xuddi shu 35 test ikkala vaqtinchalik store `:memory:` bo‘lganda bitta test oqimida o‘tdi. Bu sababdan birinchi urinish takror sanalmadi. Dastlabki muhit sababini aniq tasdiqlash uchun foydalanuvchi bazasiga murojaat qilinmadi. [`new` · calculate_order_store.rs:30](../../../src/store/calculate_order_store.rs#L30)

## V2

| To‘plam | Kesim | Kiritilgan fayl | O‘tdi |
|---|---|---|---|
| V1 | Rollar, queue, WIP va reaktivatsiya | 20 | 247 |
| V2 | Tayyorlov, kesish va o‘lchov | 29 | 176 |
| V3 | Paddon, qolip, qaytim va chiqindi | 44 | 348 |
| V4 | Inventar, worker va admin oynalari | 6 | 81 |
| Jami | V2 tanlovi | 99 | 852 |

V2 takrori · Ikkinchi Flutter tanlovining parallel chiqishida bitta fayl uchun nom ko‘rinmadi. Uni alohida qayta ishga tushirishda master pending rejani tahrirlashi va aktiv rulonlar read-only bo‘lishi haqidagi 1 ta widget sinovi o‘tdi. Jamiga ikkinchi marta qo‘shilmadi. [`test · master edits the saved plan in place and running rolls stay read-only` · preparation_cutting_edit_screen_test.dart:18](../../../../accord_mobile_v2/test/preparation_cutting_edit_screen_test.dart#L18)

V3 dagi `daily waste for tayyorlovIshchisi` testi mock 200 oldi. ERP ning shu profilga javobi bilan birgalikdagi haqiqiy so‘rov bajarilmadi. [CR-DAILYWASTE-003](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-003) · [F6](../inconsistencies/README.md#f6).

## Qayta bajarish uchun parametrlar

Buyruqlar tegishli Samsung reposining ildizida bajariladi. E09 da muvaffaqiyatli qayta urinish berilgan. Test tanlovlari PostgreSQLga qarshi mustaqil integratsiya sinovini o‘z ichiga olmaydi. E02 ichidagi CPU tajribasi odatdagi ignored holatida.

### E00

```sh
accord-ssd erp cargo test --offline --locked --features verification --test temporary_pause
```

### E01

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- core::production_map::tests:: core::production_map::queue::policy::tests:: http::router::mobile::brigader::tests::
```

### E02

```sh
accord-ssd erp cargo test --offline --locked --features verification --test rezka_wip_completion_waste --test scoped_freeze --test worker_queue_window --test order_scan_bootstrap -- --skip postgres_
```

Yakka takror E02R

```sh
accord-ssd erp cargo test --offline --locked --features verification --test worker_queue_window -- page_stream::worker_list::worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order --exact
```

### E03

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- admin_route_tests::rezka_master:: admin_route_tests::completion_requests:: admin_rejects_zero_output_completion_request_and_notifies_worker legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not
```

### E04

```sh
accord-ssd erp cargo test --offline --locked --features verification --test layer_remainder_wip --test layer_remainder_http --test wip_producer_history -- --skip postgres_
```

### E05

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- core::raw_material_split:: core::preparation::tests:: core::preparation::cutting_work::tests:: http::rezka_route_tests:: admin_route_tests::order_alerts::order_alert_material_routes_by_role_and_reuses_retry_id admin_route_tests::order_alerts::order_alert_qolip_skips_blocked_and_removed_recipients admin_route_tests::order_alerts::order_alert_partial_failure_can_retry_without_duplicate_messages admin_route_tests::order_alerts::order_alert_reports_missing_recipients_and_rejects_invalid_targets
```

### E06

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- admin_route_tests::material_start_receipt:: admin_route_tests::raw_materials::assignment_flow:: admin_route_tests::raw_materials::stock_and_rolls:: admin_route_tests::supply_tasks:: http::gscale_route_tests::rps_batch:: http::gscale_route_tests::order_materials:: http::gscale_route_tests::material_receipt:: --skip live_ --skip supply_tasks_live --skip postgres_
```

### E07

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- admin_route_tests::boyoqchi_returned_paint:: core::returned_paint::tests:: material_link_permissions_and_explicit_selection core::qolip::service_tests:: core::qolip::rework_tests::
```

### E08

```sh
accord-ssd erp cargo test --offline --locked --features verification --test metalayzer --test metalayzer_role --test active_paddon_snapshot_cache --test waste_bin_options -- --skip postgres_
```

### E09

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- admin_route_tests::qolip_alternative_sets:: admin_route_tests::qolip_automatic_start:: admin_route_tests::qolip_checkout:: admin_route_tests::qolip_paddon_access:: admin_route_tests::qolip_return_move:: admin_route_tests::qolip_reworks:: admin_route_tests::qolip_set_names:: admin_route_tests::qolipchi_workers:: --skip postgres_ --test-threads=1
```

### E10

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- admin_route_tests::active_paddon:: admin_route_tests::paddon_visibility:: admin_route_tests::paddon_unlock:: admin_route_tests::paddon_management:: admin_route_tests::paddon_qr_print:: admin_route_tests::werka_paddon_receipt:: admin_route_tests::queue_history:: bosma_astatka_http_reports_without_changing_running_paused_or_completed_work admin_route_tests::output_stats:: admin_route_tests::order_edit:: admin_route_tests::qolip_product_transfer::qolip_product_transfer_requires_qolipchi_even_for_admin --skip postgres_ --test-threads=1
```

### E11

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --test warehouse_qr -- --test-threads=1
```

### E12

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- training_order_request_accepts_mobile_decimal_roll_count new_training_order_snapshots_rezka_frame_count cold_glue_training_reuses_lamination_input_and_preserves_its_identity laminatsiya_training_map_gets_virtual_bosma_input rezka_training_map_gets_virtual_laminatsiya_input training_input_batch_set_uses_partial_then_full_completion training_input_qr_order_id_is_case_insensitive training_selection_is_independent_of_display_rename training_virtual_input_cannot_be_a_production_apparatus_id unsupported_training_map_does_not_get_virtual_input training_output_uses_meter_when_progress_quantity_is_missing rezka_training_output_matches_production_frame_fan_out intermediate_training_rezka_uses_configured_output_groups rezka_training_output_requires_kadr_count_before_state_change core::production_map::paddon::weights::tests:: --test-threads=1
```

### E13

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- explicit_measured_gross_is_distinct_from_finished_goods bobina_validation_uses_stored_precision_and_preserves_unknowns correction_bobina_validation_uses_resulting_measured_gross missing_gross_or_core_is_unknown_independently sold_bobina_counts_in_net_even_when_its_weight_is_unknown empty_is_zero_and_duplicate_members_are_counted_once partial_pallet_does_not_report_a_partial_sum_as_total six_decimal_sum_has_no_binary_noise invalid_weights_and_core_larger_than_gross_are_unknown audit_compares_stored_precision_and_only_kg actual_kg_correction_synchronizes_gross_and_metadata_preserves_it gross_zero_and_sub_micro_measurements_are_unknown removed_correction_is_unknown_and_zero_core_is_known overflowing_sums_are_unknown --test-threads=1
```

### E14

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --test lamination_settings
```

### E15

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- core::inventory_movements:: admin_route_tests::inventory_movements:: stock_entry_route_tests:: system::inventory_live_tests:: admin_warehouses_returns_real_warehouse_names admin_warehouses_filters_by_parent warehouse_items_are_filtered_searched_and_paginated_on_the_backend legacy_true_warehouse_scope_remains_name_keyed admin_can_create_general_warehouse_and_list_it_for_gscale apparatus_assignment_rejects_syntactically_valid_nonexistent_id warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers admin_can_remove_one_warehouse_assignment admin_deletes_empty_warehouse_and_its_assignments warehouse_products_require_confirmation_and_active_reservations_block_delete material_taminotchi_warehouses_are_limited_to_assigned_warehouses werka_gscale_warehouses_are_limited_to_assigned_warehouses werka_without_assignment_gets_an_empty_warehouse_catalog material_taminotchi_warehouse_summary_uses_assigned_warehouses_only werka_warehouse_summary_and_items_use_assigned_warehouse_scope material_taminotchi_sees_only_own_warehouse_assignments --test-threads=1
```

### E16

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --test queue_commit_invalidation -- --test-threads=1
```

### E17

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- admin_route_tests::queue_progress::bosma:: admin_route_tests::queue_progress::laminatsiya:: core::formula_tests:: core::formula::runtime_mix::tests:: --test-threads=1
```

### E18

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib -- same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope live_noop_is_silent_but_next_material_delta_rebases_over_proven_steps heartbeat_checkpoint_advances_noop_without_changing_any_fields scope_change_and_oversized_delta_require_canonical_resync preflight_relevance_preserves_shared_machine_and_cross_stage_dependencies unloaded_order_routes_remain_dependencies_of_a_bounded_queue_window sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations --test-threads=1
```

### V1

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded \
  test/app_route_capability_test.dart \
  test/brigader_role_test.dart \
  test/cancel_start_api_test.dart \
  test/metalayzer_role_test.dart \
  test/preparation_cutting_test.dart \
  test/preparation_material_flow_contract_test.dart \
  test/preparation_production_journal_test.dart \
  test/preparation_responsibilities_test.dart \
  test/production_map_laminatsiya_eligibility_test.dart \
  test/raw_material_split_test.dart \
  test/resume_re_pause_api_test.dart \
  test/rezka_master_role_test.dart \
  test/rezka_output_deviation_test.dart \
  test/roll_weight_validation_test.dart \
  test/stage_work_control_test.dart \
  test/temporary_pause_api_test.dart \
  test/wip_status_chip_test.dart \
  test/work_reactivation_api_test.dart \
  test/work_reactivation_reclose_api_test.dart \
  test/worker_order_rules_test.dart
```

### V2

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded \
  test/preparation_cutting_work_screen_test.dart \
  test/preparation_workers_screen_test.dart \
  test/preparation_cutting_edit_screen_test.dart \
  test/preparation_formula_orders_test.dart \
  test/preparation_formula_traceability_test.dart \
  test/preparation_warehouse_management_test.dart \
  test/preparation_order_consumption_test.dart \
  test/preparation_material_management_test.dart \
  test/preparation_inventory_test.dart \
  test/preparation_formula_variants_test.dart \
  test/preparation_formula_start_test.dart \
  test/preparation_screw_shares_test.dart \
  test/preparation_scale_receipt_test.dart \
  test/preparation_apparatus_width_range_test.dart \
  test/preparation_formula_catalog_test.dart \
  test/preparation_snapshot_recovery_test.dart \
  test/preparation_formula_estimates_test.dart \
  test/paddon_weight_totals_test.dart \
  test/bobina_weights_test.dart \
  test/wip_qr_reprint_test.dart \
  test/layer_roll_journal_test.dart \
  test/material_link_request_test.dart \
  test/worker_material_use_panel_test.dart \
  test/order_alert_button_test.dart \
  test/waste_bins_test.dart \
  test/opening_wip_rules_test.dart \
  test/rezka_output_report_api_test.dart \
  test/rezka_output_report_read_api_test.dart \
  test/stage_freeze_contract_test.dart
```

### V3

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded \
  test/active_rezka_paddon_test.dart \
  test/admin_paddon_qr_report_view_test.dart \
  test/admin_training_api_test.dart \
  test/admin_training_mode_bridge_test.dart \
  test/admin_training_order_flow_test.dart \
  test/aparatchi_paddon_bobina_summary_test.dart \
  test/aparatchi_paddon_qr_addition_test.dart \
  test/aparatchi_paddon_wip_sheet_test.dart \
  test/aparatchi_paddons_test.dart \
  test/bosma_astatka_api_test.dart \
  test/gscale_batch_endpoints_test.dart \
  test/lamination_cold_glue_diameter_warning_test.dart \
  test/lamination_layer_remainder_api_test.dart \
  test/lamination_layer_remainder_sheet_test.dart \
  test/laminatsiya_astatka_api_test.dart \
  test/material_receipt_batch_order_test.dart \
  test/metalayzer_test.dart \
  test/paddon_and_stock_endpoints_test.dart \
  test/paddon_apparatus_scope_test.dart \
  test/paddon_bluetooth_label_test.dart \
  test/paddon_print_workflow_test.dart \
  test/paddon_products_test.dart \
  test/paddon_transfer_test.dart \
  test/paddon_unlock_test.dart \
  test/preparation_formula_reuse_test.dart \
  test/preparation_formula_variant_actions_test.dart \
  test/qolip_archive_paddon_cards_test.dart \
  test/qolip_archive_paddon_detail_ui_test.dart \
  test/qolip_bulk_issue_flow_test.dart \
  test/qolip_checkout_ledger_test.dart \
  test/qolip_paddon_long_press_test.dart \
  test/qolip_paddon_print_api_test.dart \
  test/qolip_product_transfer_test.dart \
  test/qolip_rework_request_id_test.dart \
  test/qolip_start_settings_api_test.dart \
  test/qolip_tasks_test.dart \
  test/qolip_warehouse_ownership_test.dart \
  test/returned_paint_draft_store_test.dart \
  test/returned_paint_models_test.dart \
  test/supply_tasks_widget_test.dart \
  test/werka_paddon_api_test.dart \
  test/werka_paddon_receive_test.dart \
  test/worker_daily_waste_screen_test.dart \
  test/worker_paddon_apparatus_tabs_test.dart
```

### V4

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded \
  test/production_order_calculation_test.dart \
  test/admin_production_map_live_delta_test.dart \
  test/worker_queue_warm_store_test.dart \
  test/worker_queue_window_api_test.dart \
  test/inventory_movements_test.dart \
  test/inventory_view_store_test.dart
```

### Yakka widget takrori

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/preparation_cutting_edit_screen_test.dart
```
