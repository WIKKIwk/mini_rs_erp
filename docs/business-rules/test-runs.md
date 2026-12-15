# Sinovlar qaydi · 2026-12-15

[Qamrov](TESTS.md) · [Tafovut va xatolar](inconsistencies.md) · [Test nomi](TEST-INDEX.md) · [Indeks](INDEX.md)

ERP uchun `mini_rs_erp`, Flutter uchun `accord_mobile_v2` katalogida bajarilgan buyruqlar. Raqamlar bir buyruq ichidagi test runner hisobotidir. Tanlangan to‘plamlar butun repo natijasi sifatida ishlatilmaydi. Bazani tayyorlaydigan yoki server tinglashini talab qiladigan ssenariylar alohida qoldirildi. `--ignored` ishlatilmadi.

- Rustda test targeti va to‘liq nom bo‘yicha oxirgi natija olindi. 1363 natija qatoridan 1351 xil test. 1336 o‘tdi, 3 takroran yiqildi, 12 ignored. E18 tarixda qoldi, shu test oxirgi natijada E19 bo‘yicha o‘tgan. E07 va E12 dagi kompilyatsiya xatolari bu uchta yiqilishga qo‘shilmadi.
- Flutterda 244 alohida kirish fayli bo‘yicha 3345 ta muvaffaqiyatli natijadan V09 va V12 dagi 54 ta takror chiqarildi. Qolgan 3291 ta misol o‘tdi. Bitta parametrli test bir necha misolga yoyilishi mumkin. V11 va V14 da faqat ko‘rsatilgan filtrdagi misollar ishga tushdi.
- Natijalar sinovlar va katalog o‘rtasida birga-bir mos kelmaydi. Bir sinov ko‘p kartaga, bitta qoida esa bir nechta testga tegishli bo‘lishi mumkin. Bir xil Rust nomi uchun qayta urinishlar, Flutterda fayl birikmalari va part fayllarini [test indeksidan](TEST-INDEX.md) kuzating.

| Buyruq | O‘tdi | Yiqildi | Ignored | Izoh |
|---|---|---|---|---|
| [E01](#e01) | 44 | 1 | 1 | C-01 dagi nazorat qiymati mos emas. |
| [E02](#e02) | 17 | 1 | 1 | C-01 bitta oqimda ham takrorlandi. |
| [E03](#e03) | 53 | 0 | 0 | — |
| [E04](#e04) | 692 | 0 | 2 | — |
| [E05](#e05) | 23 | 0 | 4 | — |
| [E06](#e06) | 37 | 0 | 0 | — |
| [E07](#e07) | 0 | 0 | 0 | E0063 sabab ikkita target kompilyatsiyasi to‘xtadi. Alohida rps_batch_codes E08 ga ajratilgan. |
| [E08](#e08) | 9 | 0 | 0 | — |
| [E09](#e09) | 19 | 1 | 4 | C-02 da 500 olindi. |
| [E10](#e10) | 0 | 1 | 0 | C-02 alohida testda ham takrorlandi. |
| [E11](#e11) | 81 | 0 | 1 | — |
| [E12](#e12) | 0 | 0 | 0 | Faqat cargo check. 18 ta test targetidan uchtasida E0063. Bajarilgan test sifatida sanalmadi. |
| [E13](#e13) | 40 | 0 | 0 | — |
| [E14](#e14) | 4 | 1 | 0 | C-03 da 403 olindi. |
| [E15](#e15) | 0 | 1 | 0 | C-03 alohida testda ham takrorlandi. |
| [E16](#e16) | 49 | 0 | 0 | — |
| [E17](#e17) | 51 | 0 | 0 | — |
| [E18](#e18) | 55 | 1 | 0 | SQLite store ochilishida bir martalik xato, E19 ga qarang. |
| [E19](#e19) | 1 | 0 | 0 | E18 dagi collection_update_and_delete_require_current_revision yakka qayta sinovda o‘tdi. |
| [E20](#e20) | 17 | 0 | 0 | — |
| [E21](#e21) | 13 | 0 | 0 | — |
| [E22](#e22) | 3 | 0 | 0 | — |
| [E23](#e23) | 12 | 0 | 0 | — |
| [E24](#e24) | 25 | 0 | 0 | — |
| [E25](#e25) | 17 | 0 | 0 | mini_rs_gscale_domain crate sinovlari. |
| [E26](#e26) | 16 | 0 | 0 | — |
| [E27](#e27) | 21 | 0 | 0 | — |
| [E28](#e28) | 11 | 0 | 0 | PostgreSQL manzili env orqali chiqarilgan. O‘nta QR tuzatish va bitta Pause normallashtirish sinovi. |
| [E29](#e29) | 9 | 0 | 0 | Yana to‘qqizta HTTP qaror testi, E28 dagi misol chiqarildi. |
| [E30](#e30) | 4 | 0 | 0 | Sessiyani bekor qilish, JSON va LMDB, parallel o‘qish. Vaqtinchalik lokal fayllar. |
| [E31](#e31) | 6 | 0 | 0 | Rulon eni va tayyorlov istisnosi, biriktirish, miqdor va canonical joy. Linker compact unwind bo‘yicha ogohlantirdi. |
| [E32](#e32) | 7 | 0 | 0 | E31 da yig‘ilgan test dasturi. Rezka, 6 yo‘nalish va rad etishlar. ERP test manbasi 3f3fbdfd holatiga mos. |
| [E33](#e33) | 7 | 0 | 0 | E32 dagi 7 test ikkinchi Resume uchun shaxs va rol tekshiruvi qo‘shilgach takrorlandi. Yig‘indida bir marta sanaldi. |
| [V01](#v01) | 248 | 0 | 0 | — |
| [V02](#v02) | 1429 | 0 | 0 | — |
| [V03](#v03) | 598 | 0 | 0 | — |
| [V04](#v04) | 319 | 0 | 0 | — |
| [V05](#v05) | 94 | 0 | 0 | — |
| [V06](#v06) | 39 | 0 | 0 | — |
| [V07](#v07) | 154 | 0 | 0 | — |
| [V08](#v08) | 45 | 0 | 0 | — |
| [V09](#v09) | 52 | 0 | 0 | Oldin o‘tgan yetti fayl bir oqimda takrorlandi. 52 ta takror yig‘indidan chiqarildi. |
| [V10](#v10) | 339 | 0 | 0 | — |
| [V11](#v11) | 1 | 0 | 0 | Savdo rolini ajratish bo‘yicha bitta test tanlandi. |
| [V12](#v12) | 2 | 0 | 0 | V10 faylidagi ikki sarlavha aniq qayta tekshirildi. Umumiy hisobga ikkinchi marta kiritilmadi. |
| [V13](#v13) | 7 | 0 | 0 | AppSession va saqlangan hisoblar boshqaruvchisi. Mahalliy test obyektlari. |
| [V14](#v14) | 18 | 0 | 0 | 10 ta API va 8 ta widget misoli. Faqat CR-REPAUSE- filtri. Bir yangi kirish fayli, ikkinchisi oldingi to‘plamda ham qatnashgan. |

## Kutilganidan farq qilgan natijalar

| Dalil | Holat |
|---|---|
| E01, E02 | [`complete_queue_controls_and_store_reads_match_original_library`:309](../../tests/queue_opening_projection.rs#L309) · [BR-QUEUE-001](rules/queue.md#br-queue-001) · [C-01](inconsistencies.md#c-01) |
| E09, E10 | [`explicit_cut_plan_mismatch_has_node_details_and_no_writes`:143](../../tests/template_plan_contract.rs#L143) · [BR-MAP-006](rules/map.md#br-map-006) · [C-02](inconsistencies.md#c-02) |
| E14, E15 | [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order`:301](../../tests/worker_queue_window/worker_list.rs#L301) · [BR-SYNC-002](rules/sync.md#br-sync-002) · [C-03](inconsistencies.md#c-03) |
| E18, E19 | [`new`:30](../../src/store/calculate_order_store.rs#L30) · [BR-MACHINE-009](rules/machine.md#br-machine-009) · `calculate order sqlite store unavailable: store failed`. Yakka sinov o‘tdi. Sababi qat’iy aniqlanmadi. |

**FormulaLine** uchun `E0063` — `additive` maydoni berilmagan. [BR-FORMULA-001](rules/formula.md#br-formula-001) · [BR-FORMULA-002](rules/formula.md#br-formula-002) · [BR-FORMULA-003](rules/formula.md#br-formula-003) · [BR-FORMULA-004](rules/formula.md#br-formula-004) · [BR-FORMULA-005](rules/formula.md#br-formula-005) · [BR-FORMULA-006](rules/formula.md#br-formula-006) · [BR-FORMULA-008](rules/formula.md#br-formula-008).

- E07 · [`tests/preparation_formula_variants.rs:280`](../../tests/preparation_formula_variants.rs#L280) · [`tests/preparation_formula_variants.rs:429`](../../tests/preparation_formula_variants.rs#L429)
- E07 · [`tests/preparation_screw_shares.rs:195`](../../tests/preparation_screw_shares.rs#L195)
- E12 · [`tests/preparation_formula_traceability.rs:287`](../../tests/preparation_formula_traceability.rs#L287) · [`tests/preparation_formula_traceability.rs:291`](../../tests/preparation_formula_traceability.rs#L291)
- E12 · [`tests/preparation_formula_sets.rs:31`](../../tests/preparation_formula_sets.rs#L31)
- E12 · [`tests/preparation_formula_orders.rs:32`](../../tests/preparation_formula_orders.rs#L32)

**Runner o‘tkazib yuborgan Rust sinovlari**

- E02 · `queue_opening_projection / capture_projection_baseline`
- E04 · `lib / core::production_map::chain::projection::tests::projection_snapshot_latency_benchmark`
- E04 · `lib / core::production_map::service::mutation_guard::tests::benchmark_independent_apparatus_guards`
- E05 · `metalayzer / postgres_mark_is_atomic_scoped_idempotent_and_retains_other_fields`
- E05 · `rezka_wip_completion_waste / postgres_unsaved_issue_waste_survives_order_and_closed_history_reads`
- E05 · `scoped_freeze / postgres_stage_hold_survives_restart_and_global_overlay_release`
- E05 · `wip_producer_history / postgres_producer_history_filters_before_limit_and_pages_to_old_free_output`
- E09 · `stage_topology_projection / repeated_compiled_projection_workload`
- E09 · `template_plan_contract / postgres_http_fork_failure_atomicity_and_parallel_retry`
- E09 · `template_plan_contract / postgres_paused_rezka_http_resume_preserves_persistent_input`
- E09 · `template_plan_contract / postgres_template_identity_contract`
- E11 · `lib / http::admin_route_tests::qolip_product_transfer::qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres`

## E01

44 o‘tdi, 1 yiqildi, 1 o‘tkazib yuborildi. C-01 dagi nazorat qiymati mos emas.

```sh
accord-ssd erp cargo test --locked --offline --features verification --test temporary_pause --test layer_remainder_wip --test metalayzer_role --test order_scan_bootstrap --test queue_opening_projection -- --test-threads=2
```

## E02

17 o‘tdi, 1 yiqildi, 1 o‘tkazib yuborildi. C-01 bitta oqimda ham takrorlandi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --no-fail-fast --test temporary_pause --test queue_opening_projection -- --test-threads=1
```

## E03

53 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- production_map::queue_state::tests production_map::wip_route_tests production_map::stage_execution_tests production_map::layer_remainder_tests production_map::service_mutation_guard_tests admin_route_tests::rezka_master:: admin_route_tests::brigader_permissions:: router::mobile::sales::tests preparation_tests:: formula_tests:: raw_material_split_tests:: returned_paint_inline_tests:: --test-threads=2
```

## E04

692 o‘tdi, 0 yiqildi, 2 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- core::production_map:: core::preparation:: core::returned_paint:: core::raw_material_split:: http::admin_route_tests::active_paddon:: http::admin_route_tests::batch_move_advanced:: http::admin_route_tests::batch_move_basic:: http::admin_route_tests::boyoqchi_returned_paint:: http::admin_route_tests::completion_rejections:: http::admin_route_tests::completion_requests:: http::admin_route_tests::material_start_receipt:: http::admin_route_tests::opening_wip:: http::admin_route_tests::order_alerts:: http::admin_route_tests::order_edit:: http::admin_route_tests::output_stats:: http::admin_route_tests::paddon_management:: http::admin_route_tests::paddon_qr_print:: http::admin_route_tests::paddon_unlock:: http::admin_route_tests::paddon_visibility:: http::admin_route_tests::print_val:: http::admin_route_tests::production_map_basic:: http::admin_route_tests::production_map_save_order:: http::admin_route_tests::production_map_validation:: http::admin_route_tests::progress_qr_order_control:: http::admin_route_tests::qolip_automatic_start:: http::admin_route_tests::qolip_checkout:: http::admin_route_tests::qolip_reworks:: http::admin_route_tests::queue_history:: http::admin_route_tests::queue_progress:: http::admin_route_tests::raw_materials:: http::admin_route_tests::rezka_output_report:: http::admin_route_tests::run_capabilities:: http::admin_route_tests::werka_paddon_receipt:: --skip queue_state::tests --skip correction_integrity --skip qolip_resume_replacement --test-threads=2
```

## E05

23 o‘tdi, 0 yiqildi, 4 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --no-fail-fast --test rezka_wip_completion_waste --test scoped_freeze --test wip_producer_history --test metalayzer --test preparation_material_estimates --test lamination_settings --test layer_remainder_http -- --test-threads=2
```

## E06

37 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- core::rps_batch:: http::gscale_route_tests:: db::postgres_preparation::formula_live::tests http::handlers::preparation::orders_tests:: --skip live_rps_batch --test-threads=2
```

## E07

Kompilyatsiya to‘xtadi. E0063 sabab ikkita target kompilyatsiyasi to‘xtadi. Alohida rps_batch_codes E08 ga ajratilgan.

```sh
accord-ssd erp cargo test --offline --locked --features verification --no-fail-fast --test preparation_formula_variants --test preparation_screw_shares --test rps_batch_codes -- --test-threads=2
```

## E08

9 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --no-fail-fast --test rps_batch_codes --test active_paddon_snapshot_cache --test waste_bin_options -- --test-threads=2
```

## E09

19 o‘tdi, 1 yiqildi, 4 o‘tkazib yuborildi. C-02 da 500 olindi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --no-fail-fast --test template_plan_contract --test stage_topology_projection --test frozen_worker_qr --test queue_commit_invalidation --test warehouse_qr -- --test-threads=2
```

## E10

0 o‘tdi, 1 yiqildi, 0 o‘tkazib yuborildi. C-02 alohida testda ham takrorlandi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --test template_plan_contract explicit_cut_plan_mismatch_has_node_details_and_no_writes -- --exact --test-threads=1
```

## E11

81 o‘tdi, 0 yiqildi, 1 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- core::rezka:: http::rezka_route_tests:: core::qolip:: http::admin_route_tests::qolip_alternative_sets:: http::admin_route_tests::qolip_cell_qr:: http::admin_route_tests::qolip_paddon_access:: http::admin_route_tests::qolip_product_transfer:: http::admin_route_tests::qolip_return_move:: http::admin_route_tests::qolip_set_names:: http::admin_route_tests::qolipchi_workers:: http::admin_route_tests::qolip_products_cache:: http::handlers::material_catalog:: http::router::mobile::brigader:: http::admin_route_tests::preparation::scanned_preparation_notes_allow http::handlers::raw_material_split:: --test-threads=2
```

## E12

Kompilyatsiya to‘xtadi. Faqat cargo check. 18 ta test targetidan uchtasida E0063. Bajarilgan test sifatida sanalmadi.

```sh
accord-ssd erp cargo check --offline --locked --features verification --keep-going -j 3 --test cancel_start --test resume_re_pause --test work_reactivation --test temporary_pause_postgres --test lamination_layer_remainder --test lamination_opening_wip_remainder --test pending_move_contract --test preparation_formula_orders --test preparation_formula_sets --test preparation_formula_traceability --test preparation_material_management --test preparation_production_journal --test preparation_warehouse_management --test qolip_catalog --test qolip_lock_scope --test raw_material_paddons --test rezka_astatka_idempotency --test waste_warehouse
```

## E13

40 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- http::admin_route_tests::supply_tasks:: http::handlers::admin::training:: http::handlers::admin::production_maps::live_delta:: http::handlers::admin::production_maps::page_live:: journal_delta_keeps_the_ordered_window_and_only_sends_new_content --skip supply_tasks_live_ --skip whole_order_window_uses_one_snapshot --test-threads=2
```

## E14

4 o‘tdi, 1 yiqildi, 0 o‘tkazib yuborildi. C-03 da 403 olindi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --test worker_queue_window -- worker_list_http_matches_existing_windows_ranks_and_cursors_without_domain_records worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order worker_detail_history_fallback_requires_persisted_assigned_apparatus_history worker_list_pins_active_order_and_preserves_free_pick_search_semantics all_window_keeps_the_workers_complete_history --test-threads=1
```

## E15

0 o‘tdi, 1 yiqildi, 0 o‘tkazib yuborildi. C-03 alohida testda ham takrorlandi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --test worker_queue_window -- worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order --test-threads=1
```

## E16

49 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- core::inventory_movements:: http::admin_route_tests::inventory_movements:: http::admin_route_tests::warehouses_groups:: http::admin_route_tests::calculate_materials:: http::stock_entry_route_tests:: http::handlers::admin::system::inventory_live:: http::admin_route_tests::preparation::preparation_production_journal http::handlers::admin::production_maps::worker_snapshot:: --test-threads=2
```

## E17

51 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- core::calculate_materials:: http::admin_route_tests::auth_roles:: http::admin_route_tests::workers:: http::admin_route_tests::system_users:: http::admin_route_tests::factory_locations:: core::worker_groups:: core::authz:: core::apparatus_collections:: core::factory_locations:: --test-threads=2
```

## E18

55 o‘tdi, 1 yiqildi, 0 o‘tkazib yuborildi. SQLite store ochilishida bir martalik xato, E19 ga qarang.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- core::combo:: core::calculate_orders core::order_layout:: core::apparatus_standard::service::tests:: core::system_users:: http::admin_route_tests::combos:: http::admin_route_tests::item_groups:: http::admin_route_tests::apparatus_collections:: http::calculate_route_tests:: http::handlers::calculate_image:: http::handlers::admin::combos:: store::calculate_order_store:: --test-threads=2
```

## E19

1 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. E18 dagi collection_update_and_delete_require_current_revision yakka qayta sinovda o‘tdi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib http::admin_route_tests::apparatus_collections::collection_update_and_delete_require_current_revision -- --exact --test-threads=1
```

## E20

17 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- core::admin::service::mutations::tests:: core::admin::item_customer_policy:: http::admin_route_tests::admin_edge_cases::admin_item_ http::admin_route_tests::suppliers_customers::item_cover_upload http::admin_route_tests::suppliers_customers::admin_customers_and_items http::admin_route_tests::suppliers_customers::admin_customer_list --test-threads=1
```

## E21

13 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- core::session::expiry_policy_tests:: core::admin::service::session_security:: core::auth::service_tests::raw_material_split_role core::auth::service_tests::aparatchi_login core::auth::service_tests::brigader_login --test-threads=1
```

## E22

3 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- exact_deadline_is_expired_and_optional_ttl_preserves_nonexpiring_sessions restored_sessions_without_expiry_are_removed_across_access_paths expiry_cleanup_preserves_a_newer_record_and_unrelated_json_sessions --test-threads=1
```

## E23

12 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- google_sheets::tests:: telegram::order_tests:: core::pending_orders:: http::admin_route_tests::pending_orders::pending_orders_deny alerts_route_by_kind_and_survive_restart_and_retry_without_duplicates unconfigured_role_does_not_send_and_deleted_notifier_clears_pending_alerts group_change_resets_roles_and_stale_choices_cannot_modify_new_group --test-threads=1
```

## E24

25 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- telegram::order::tests:: core::formula::runtime_mix:: runtime_mix_weights_each_layer runtime_mix_uses_catalog_gsm material_link_worker_selection_rejects_empty_duplicate_and_stale_rolls dedicated_preparation_rezka_checks_assigned_stage_and_current_width app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations sales_order_creation_catalog_requests_pass_authorization sales_creates_only_customers_and_finished_products qolip_block_rename_preserves_existing_locations preparation_cache_validates_metadata_and_shares_concurrent_forced_refreshes preparation_live_uses_checkpoints_for_unrelated_production_revisions preparation_live_delta_retains_exact_prefix_order_and_changed_positions preparation_live_replaces_baselines_after_scope_or_server_changes preparation_conditional_response_updates_metadata_without_resending_rows preparation_order_row_does_not_replace_missing_customer_with_product_code preparation_order_cursor_rejects_scope_and_revision_reuse preparation_order_query_is_bounded_and_responsibility_scope_is_stable preparation_order_material_selection_uses_only_assigned_ids --test-threads=1
```

## E25

17 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. mini_rs_gscale_domain crate sinovlari.

```sh
accord-ssd erp cargo test --locked --offline -p mini_rs_gscale_domain --lib -- --test-threads=1
```

## E26

16 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --locked --offline --features verification --lib -- order_edit_legacy_source_explains_missing_and_ambiguous_calculations order_edit_legacy_reused_source_link_selects_verified_order_not_old_template order_edit_legacy_rejects_incompatible_identity_dimensions_and_materials order_edit_activity_reasons_identify_every_guarded_history new_assignment_requires_available_unreserved_stock consumed_stock_cannot_follow_an_apparatus_transfer apparatus_transfer_events_keep_old_and_new_canonical_ids loaded_assignment_backfills_canonical_id_without_replacing_display_snapshot consumed_transition_rejects_a_silent_zero_row_update consumption_event_identity_is_scoped_to_canonical_apparatus repeated_freeze_control_writes_are_idempotent queue_event_replay_requires_original_stage_and_payload merge_write_rejects_a_stale_current_input typed_notifications_retain_identity_until_publication oversized_events_fall_back_and_receipt_only_moves_remain_silent material_link_worker_selection_limits_rolls_and_recipients --test-threads=1
```

## E27

21 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- stage_participants_is_admin_only_and_scoped_to_the_order_stage admin_order_detail_loads_creation_time_only_for_the_requested_order admin_order_pages_reject_intake_read_invalidated_during_list admin_order_pages_move_includes_unassigned_print_alternatives admin_order_pages_preserve_order_and_reject_changed_cursors admin_order_pages_search_keeps_eligible_queue_positions_in_both_policies admin_order_pages_audit_keeps_global_counts_and_pages_findings admin_order_pages_validate_window_and_keep_details_scoped admin_order_pages_archive_uses_summaries_and_loads_one_history worker_pending_report_handoff_keeps_upstream_open_reports_in_newest_history_order worker_list_keeps_report_prompts_and_freeze_guard_without_full_control_records worker_list_preflight_colours_preserve_passed_current_hold_and_global_issue_precedence all_order_colour_precedence_matches_legacy_global_and_queue_fallbacks all_order_watermarks_preserve_occurrences_and_status_fallbacks_without_graph_on_wire legacy_row_labels_preserve_trimmed_code_title_and_subtitle_fallbacks frozen_membership_survives_issue_colour_and_freeze_requested_stays_distinct sequence_rows_allow_paused_reordering_but_keep_running_trial_and_frozen_guards selected_machine_colours_preserve_global_safety_precedence passed_preflight_requires_current_matching_hold_and_execution_state free_pick_completed_occurrences_normalize_only_with_explicit_remaining_work a_rezka_total_covers_the_categories_and_category_only_reports_are_counted --test-threads=1
```

## E28

11 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. PostgreSQL manzili env orqali chiqarilgan. O‘nta QR tuzatish va bitta Pause normallashtirish sinovi.

```sh
accord-ssd erp env -u MINI_ERP_TEST_ADMIN_DATABASE_URL -u MINI_ERP_DATABASE_URL cargo test --locked --offline --features verification --lib -- queue_action_tests:: correction_integrity:: legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not --test-threads=1
```

## E29

9 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. Yana to‘qqizta HTTP qaror testi, E28 dagi misol chiqarildi.

```sh
accord-ssd erp env -u MINI_ERP_TEST_ADMIN_DATABASE_URL -u MINI_ERP_DATABASE_URL cargo test --locked --offline --features verification --lib -- http::handlers::admin::production_maps::queue_actions::tests:: --skip legacy_worker_pause_maps_to_detach_roll_but_admin_and_freeze_pause_do_not --test-threads=1
```

## E30

4 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. Sessiyani bekor qilish, JSON va LMDB, parallel o‘qish. Vaqtinchalik lokal fayllar.

```sh
accord-ssd erp env -u MINI_ERP_TEST_ADMIN_DATABASE_URL -u MINI_ERP_DATABASE_URL cargo test --locked --offline --features verification --lib -- independent_json_writers_preserve_renewal_logout_and_unrelated_updates in_flight_read_cannot_repopulate_cache_after_revocation lmdb_deletes_all_sessions_for_exact_principal lmdb_updates_and_deletes_expiry_index_entries --test-threads=1
```

## Qo‘shimcha sinovlar

Material uchun E31, Rezka uchun E32, E33 va V14 dastlabki tekshiruvdan keyin qo‘shilgan dalillar. [Manba versiyalari](README.md#qoshimcha-dalillar). E32 buyrug‘idagi fayl nomi shu yig‘ilishga xos. Uni boshqatdan yig‘ish va ishlatish uchun E33 dagi cargo filtri mos. E32 va E33 da xotiradagi saqlagich va Axum routeriga bevosita so‘rov ishlatilgan. Alohida PostgreSQL dagi ikki yangi ignored testga bu natijalar tatbiq qilinmaydi.

## E31

6 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. Rulon eni va tayyorlov istisnosi, biriktirish, miqdor va canonical joy. Linker compact unwind bo‘yicha ogohlantirdi.

```sh
accord-ssd erp env -u MINI_ERP_TEST_ADMIN_DATABASE_URL -u MINI_ERP_DATABASE_URL cargo test --locked --offline --features verification --lib -- dimension_tests:: preparation_roll_is_attached_but_only_cut_children_are_executable quantity_ledger_preserves_received_consumed_remaining_invariant staged_placement_matches_canonical_id_not_display_name --test-threads=1
```

## E32

7 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. E31 da yig‘ilgan test dasturi. Rezka, 6 yo‘nalish va rad etishlar. ERP test manbasi 3f3fbdfd holatiga mos.

```sh
accord-ssd erp env -u MINI_ERP_TEST_ADMIN_DATABASE_URL -u MINI_ERP_DATABASE_URL target/debug/deps/mini_rs_erp-6f6712c69e8c6811 '::cross_role::resume::' --test-threads=1
```

## E33

7 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. E32 dagi 7 test ikkinchi Resume uchun shaxs va rol tekshiruvi qo‘shilgach takrorlandi. Yig‘indida bir marta sanaldi.

```sh
accord-ssd erp env -u MINI_ERP_TEST_ADMIN_DATABASE_URL -u MINI_ERP_DATABASE_URL cargo test --locked --offline --features verification --lib -j 1 -- '::cross_role::resume::' --test-threads=1
```

## V01

248 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/route_access_test.dart test/app_route_capability_test.dart test/rezka_master_role_test.dart test/brigader_role_test.dart test/metalayzer_role_test.dart test/cancel_start_api_test.dart test/resume_re_pause_api_test.dart test/temporary_pause_api_test.dart test/work_reactivation_api_test.dart test/work_reactivation_reclose_api_test.dart test/preparation_production_journal_test.dart test/preparation_cutting_test.dart test/preparation_formula_estimates_test.dart test/preparation_screw_shares_test.dart test/preparation_responsibilities_test.dart test/preparation_order_consumption_test.dart test/production_map_chain_test.dart test/production_map_pechat_rules_test.dart test/worker_order_rules_test.dart test/production_order_calculation_test.dart test/production_order_lifecycle_test.dart test/stage_work_control_test.dart test/opening_wip_rules_test.dart test/rezka_astatka_api_test.dart test/rezka_output_deviation_test.dart test/worker_queue_window_api_test.dart test/wip_qr_reprint_test.dart test/production_map_pending_move_test.dart test/production_map_wip_facts_test.dart
```

## V02

1429 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/active_rezka_paddon_test.dart test/admin_opening_wip_api_test.dart test/admin_production_map_test_screen_test.dart test/admin_sequence_apparatus_store_test.dart test/admin_sequence_list_api_test.dart test/admin_sequence_list_decode_benchmark_test.dart test/admin_sequence_list_row_identity_test.dart test/admin_sequence_list_widget_test.dart test/admin_sequence_positions_test.dart test/admin_sequence_warm_store_test.dart test/layer_roll_journal_test.dart test/metalayzer_navigation_test.dart test/metalayzer_test.dart test/paddon_and_stock_endpoints_test.dart test/paddon_apparatus_scope_test.dart test/paddon_bluetooth_label_test.dart test/paddon_print_workflow_test.dart test/paddon_products_test.dart test/paddon_transfer_test.dart test/paddon_unlock_test.dart test/paddon_weight_totals_test.dart test/preparation_formula_catalog_test.dart test/preparation_formula_library_test.dart test/preparation_formula_orders_test.dart test/preparation_formula_receipt_preset_test.dart test/preparation_formula_reuse_test.dart test/preparation_formula_start_test.dart test/preparation_formula_traceability_test.dart test/preparation_formula_variant_actions_test.dart test/preparation_formula_variants_test.dart test/preparation_inventory_test.dart test/preparation_material_flow_contract_test.dart test/preparation_material_management_test.dart test/preparation_snapshot_recovery_test.dart test/preparation_warehouse_layout_test.dart test/preparation_warehouse_management_test.dart test/preparation_workers_screen_test.dart test/production_map_minimal_sequence_ack_test.dart test/qolip_alternative_sets_test.dart test/qolip_checkout_ledger_test.dart test/qolip_move_contract_test.dart test/qolip_panton_reuse_test.dart test/qolip_rework_request_id_test.dart test/qolip_reworks_api_test.dart test/qolip_reworks_incremental_catalog_test.dart test/qolip_reworks_screen_test.dart test/qolip_start_settings_api_test.dart test/qolip_tasks_test.dart test/raw_material_split_test.dart test/returned_paint_draft_store_test.dart test/returned_paint_models_test.dart test/rezka_output_report_api_test.dart test/rezka_output_report_read_api_test.dart test/waste_bins_test.dart test/waste_receiving_layout_test.dart test/worker_daily_waste_screen_test.dart test/worker_material_use_panel_test.dart test/worker_wip_completion_print_test.dart test/worker_wip_details_test.dart
```

## V03

598 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/admin_production_map_live_delta_test.dart test/admin_production_map_state_delta_test.dart test/admin_progress_qr_history_test.dart test/admin_progress_qr_scan_reads_test.dart test/admin_raw_material_api_test.dart test/admin_zero_output_waste_test.dart test/aparatchi_paddon_bobina_summary_test.dart test/aparatchi_paddon_qr_addition_test.dart test/aparatchi_paddon_wip_sheet_test.dart test/aparatchi_paddons_test.dart test/lamination_layer_remainder_api_test.dart test/lamination_layer_remainder_sheet_test.dart test/material_link_request_test.dart test/opened_order_edit_api_test.dart test/order_scan_bootstrap_api_test.dart test/preparation_apparatus_width_range_test.dart test/preparation_cutting_edit_screen_test.dart test/preparation_cutting_work_screen_test.dart test/preparation_orders_list_test.dart test/preparation_orders_warm_store_test.dart test/preparation_scale_receipt_test.dart test/preparation_test.dart test/preparation_work_map_screen_test.dart test/production_map_laminatsiya_eligibility_test.dart test/production_map_live_stage_test.dart test/production_map_load_api_test.dart test/production_map_models_test.dart test/production_persistent_worker_cache_test.dart test/progress_qr_lookup_policy_test.dart test/progress_qr_scoped_lookup_test.dart test/raw_material_assignment_logic_test.dart test/raw_material_assignment_scope_test.dart test/stage_freeze_contract_test.dart test/werka_paddon_api_test.dart test/werka_paddon_receive_test.dart test/worker_queue_warm_store_test.dart test/worker_queue_window_widget_test.dart test/worker_sequence_positions_test.dart
```

## V04

319 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/admin_apparatus_filter_order_test.dart test/admin_apparatus_master_data_test.dart test/admin_canonical_apparatus_contract_test.dart test/admin_paddon_qr_report_view_test.dart test/admin_raw_material_assignment_screen_test.dart test/admin_raw_material_rules_screen_test.dart test/apparatus_transfer_retry_test.dart test/gscale_batch_endpoints_test.dart test/gscale_catalog_test.dart test/gscale_material_receipt_print_test.dart test/lamination_cold_glue_diameter_warning_test.dart test/laminatsiya_astatka_api_test.dart test/material_receipt_batch_order_test.dart test/material_receipt_defaults_test.dart test/material_taminotchi_home_screen_test.dart test/qolip_bulk_issue_flow_test.dart test/qolip_bulk_move_flow_test.dart test/qolip_catalog_store_test.dart test/qolip_catalog_test.dart test/qolip_cell_qr_flow_test.dart test/qolip_legacy_location_test.dart test/qolip_paddon_print_api_test.dart test/qolip_product_molds_api_test.dart test/qolip_product_transfer_test.dart test/qolip_qr_mileage_test.dart test/qolip_set_lookup_test.dart test/qolip_storage_picker_scan_test.dart test/qolip_storage_product_picker_test.dart test/qolip_storage_test.dart test/qolip_warehouse_ownership_test.dart test/raw_material_list_assignment_test.dart test/raw_material_scan_dialog_test.dart test/roll_weight_validation_test.dart test/worker_paddon_apparatus_tabs_test.dart
```

## V05

94 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/admin_training_api_test.dart test/admin_training_mode_bridge_test.dart test/admin_training_order_flow_test.dart test/inventory_lazy_loading_test.dart test/inventory_live_screen_test.dart test/inventory_movements_test.dart test/inventory_order_summary_test.dart test/inventory_view_store_test.dart test/order_alert_button_test.dart test/supply_tasks_warm_store_test.dart test/supply_tasks_widget_test.dart test/worker_queue_warm_page_test.dart
```

## V06

39 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/admin_aparatchi_assignment_test.dart test/admin_calculate_materials_screen_test.dart test/admin_factory_locations_test.dart test/admin_worker_detail_screen_test.dart test/admin_worker_list_loading_test.dart test/admin_worker_settings_screen_test.dart test/assignment_scope_test.dart test/calculate_material_picker_visibility_test.dart test/raw_material_assignment_loading_test.dart test/werka_stock_entry_lookup_test.dart
```

## V07

154 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/admin_calculate_order_store_test.dart test/admin_calculate_orders_screen_test.dart test/admin_calculate_product_loader_test.dart test/admin_calculate_screen_test.dart test/admin_combo_item_detail_screen_test.dart test/admin_item_create_screen_test.dart test/admin_item_detail_screen_test.dart test/admin_item_group_bulk_move_loaded_test.dart test/admin_item_group_bulk_move_screen_test.dart test/admin_item_group_customer_policy_test.dart test/admin_item_group_refresh_test.dart test/calculate_api_models_test.dart test/calculate_product_picker_combo_test.dart test/item_catalog_cache_test.dart test/item_group_order_test.dart test/item_group_picker_test.dart test/production_combo_test.dart
```

## V08

45 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/admin_finished_item_detail_image_test.dart test/aparatchi_daily_work_test.dart test/app_session_capability_test.dart test/app_session_saved_account_test.dart test/mobile_api_auth_profile_test.dart test/order_product_layout_test.dart test/qolip_product_information_test.dart test/qolip_set_names_test.dart
```

## V09

52 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. Oldin o‘tgan yetti fayl bir oqimda takrorlandi. 52 ta takror yig‘indidan chiqarildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded --concurrency=1 test/paddon_transfer_test.dart test/paddon_print_workflow_test.dart test/metalayzer_test.dart test/admin_training_mode_bridge_test.dart test/preparation_cutting_test.dart test/paddon_and_stock_endpoints_test.dart test/brigader_role_test.dart
```

## V10

339 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded --concurrency=2 test/admin_opening_wip_wizard_test.dart test/admin_order_early_close_test.dart test/admin_order_page_api_test.dart test/admin_order_page_cache_test.dart test/admin_order_page_window_test.dart test/admin_orders_list_api_test.dart test/admin_production_map_queue_snapshot_test.dart test/admin_progress_qr_passport_status_test.dart test/admin_progress_qr_scan_screen_test.dart test/admin_wip_batches_screen_test.dart test/chat_order_freeze_request_card_test.dart test/factory_map_binding_api_test.dart test/factory_map_bindings_test.dart test/factory_map_mapping_test.dart test/factory_map_order_filter_test.dart test/factory_map_status_test.dart test/factory_map_stock_test.dart test/order_calculator_validation_test.dart test/order_summary_api_test.dart test/pending_order_widgets_test.dart test/pending_orders_api_test.dart test/production_persistent_snapshot_api_test.dart test/production_queue_warm_runtime_test.dart test/production_snapshot_codec_test.dart test/production_snapshot_store_test.dart test/qolip_archive_legacy_compatibility_test.dart test/qolip_archive_paddon_detail_ui_test.dart test/qolip_archive_pagination_test.dart test/qolip_paddon_long_press_test.dart test/qolip_placement_archive_refresh_test.dart test/werka_qr_scan_routing_test.dart test/werka_wip_preview_test.dart test/worker_compact_queue_widget_test.dart test/worker_list_api_test.dart
```

## V11

1 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. Savdo rolini ajratish bo‘yicha bitta test tanlandi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/sales_manager_role_test.dart --plain-name 'sales cannot enter operational administration even with stale grants'
```

## V12

2 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. V10 faylidagi ikki sarlavha aniq qayta tekshirildi. Umumiy hisobga ikkinchi marta kiritilmadi.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/worker_list_api_test.dart --name 'temporary pause display survives cache|compact list rejects malformed rows'
```

## V13

7 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. AppSession va saqlangan hisoblar boshqaruvchisi. Mahalliy test obyektlari.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded test/account_switch_controller_test.dart
```

## V14

18 o‘tdi, 0 yiqildi, 0 o‘tkazib yuborildi. 10 ta API va 8 ta widget misoli. Faqat CR-REPAUSE- filtri. Bir yangi kirish fayli, ikkinchisi oldingi to‘plamda ham qatnashgan.

```sh
accord-ssd v2 flutter test --no-pub --reporter expanded --concurrency=1 test/cross_role/resume_test.dart test/admin_production_map_test_screen_test.dart --plain-name 'CR-REPAUSE-'
```
