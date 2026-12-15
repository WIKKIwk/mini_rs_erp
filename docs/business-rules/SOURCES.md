# Manbalar bo‘yicha teskari indeks

[Indeks](INDEX.md) · [Qamrov](TESTS.md) · [Testlar](TEST-INDEX.md) · [SQL](database.md) · [Kirish yo‘llari](HTTP.md)

1046 ta fayl. Fayl nomidan izlash uchun `rg -n -F "fayl_nomi" docs/business-rules/lookup/source-*.md` buyrug‘idan foydalaning. Bir guruhda bir xil turdagi dalil va aynan bir xil kartalar to‘plami bo‘lgan satrlar turadi. SQL satri amaldagi izga bog‘langan. Migratsiya jadval orqali, router va mijoz yo‘li tegishli HTTP yoki ekran orqali bog‘langan. Bunday aloqa barcha SQL tarmoqlari bajarilganini yoki sahifada amal doim ochiqligini anglatmaydi.

ERP yo‘llari `mini_rs_erp/`, `lib/` va `test/` bilan boshlanadigan V2 yo‘llari `accord_mobile_v2/` ga nisbatan yozilgan. Bu yerga karta, iz, HTTP, navigatsiya va DB registrlaridagi fayllar kiritilgan.

| Qism | Birinchi fayl | Oxirgi fayl | Fayl |
|---|---|---|---|
| [01](lookup/source-01.md) | `crates/mini_rs_gscale_domain/src/service.rs` | `lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart` | 21 |
| [02](lookup/source-02.md) | `lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart` | `lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart` | 21 |
| [03](lookup/source-03.md) | `lib/src/core/api/admin/mobile_api_admin_raw_materials_helpers_part_02.dart` | `lib/src/core/api/admin/mobile_api_material_start_receipt.dart` | 21 |
| [04](lookup/source-04.md) | `lib/src/core/api/admin/mobile_api_opened_order_edit.dart` | `lib/src/core/api/metalayzer/mobile_api_metalayzer.dart` | 21 |
| [05](lookup/source-05.md) | `lib/src/core/api/mobile_api.dart` | `lib/src/core/api/qolip/mobile_api_qolip_products_cache.dart` | 21 |
| [06](lookup/source-06.md) | `lib/src/core/api/qolip/mobile_api_qolip_reworks.dart` | `lib/src/core/session/accounts/account_switch_controller.dart` | 21 |
| [07](lookup/source-07.md) | `lib/src/core/session/accounts/account_switch_runtime.dart` | `lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_01.dart` | 21 |
| [08](lookup/source-08.md) | `lib/src/features/admin/presentation/admin_item_group_create_screen_widgets_part_01.dart` | `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart` | 21 |
| [09](lookup/source-09.md) | `lib/src/features/admin/presentation/admin_worker_settings_screen_models_part_03.dart` | `lib/src/features/directory/presentation/party/party_actions.dart` | 21 |
| [10](lookup/source-10.md) | `lib/src/features/directory/presentation/party/party_detail_screen.dart` | `lib/src/features/material_link/presentation/material_link_request_card.dart` | 21 |
| [11](lookup/source-11.md) | `lib/src/features/material_link/presentation/material_link_request_panel.dart` | `lib/src/features/preparation/presentation/preparation_cutting_live.dart` | 21 |
| [12](lookup/source-12.md) | `lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart` | `lib/src/features/production/data/opening_wip_print.dart` | 21 |
| [13](lookup/source-13.md) | `lib/src/features/production/data/production_order_metrics.dart` | `lib/src/features/production/presentation/orders/detail/read_only_helpers.dart` | 21 |
| [14](lookup/source-14.md) | `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart` | `lib/src/features/production/presentation/orders/sync/live_state.dart` | 21 |
| [15](lookup/source-15.md) | `lib/src/features/production/presentation/orders/transfer/move_helpers.dart` | `lib/src/features/qolip/presentation/qolip_checkout_return.dart` | 21 |
| [16](lookup/source-16.md) | `lib/src/features/qolip/presentation/qolip_checkouts_screen_models_part_01.dart` | `lib/src/features/qolip/presentation/qolip_products_reworks.dart` | 21 |
| [17](lookup/source-17.md) | `lib/src/features/qolip/presentation/qolip_products_screen.dart` | `lib/src/features/raw_materials/presentation/settings/settings_actions.dart` | 21 |
| [18](lookup/source-18.md) | `lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart` | `migrations/postgres/0010_returned_paint_image_workflow.sql` | 21 |
| [19](lookup/source-19.md) | `migrations/postgres/0014_raw_material_stock_corrections.sql` | `migrations/postgres/0039_rezka_roll_fanout.sql` | 21 |
| [20](lookup/source-20.md) | `migrations/postgres/0040_laminatsiya_astatka_reports.sql` | `migrations/postgres/0064_canonical_material_rule_apparatus_id.sql` | 21 |
| [21](lookup/source-21.md) | `migrations/postgres/0065_canonical_apparatus_cutover.sql` | `migrations/postgres/0088_order_run_session_stage_identity.sql` | 21 |
| [22](lookup/source-22.md) | `migrations/postgres/0089_progress_batch_typed_payload_mirrors.sql` | `migrations/postgres/0112_opened_order_edit.sql` | 21 |
| [23](lookup/source-23.md) | `migrations/postgres/0113_preparation_receipts_catalog_items.sql` | `migrations/postgres/0137_qolip_set_integrity.sql` | 21 |
| [24](lookup/source-24.md) | `migrations/postgres/0138_incremental_wip_lifecycle.sql` | `migrations/postgres/0158_preparation_formula_sets.sql` | 21 |
| [25](lookup/source-25.md) | `migrations/postgres/0159_preparation_screw_shares.sql` | `migrations/postgres/0180_qolip_paddon_delete.sql` | 21 |
| [26](lookup/source-26.md) | `migrations/postgres/0181_preparation_order_formula_exclusions.sql` | `migrations/postgres/0203_preparation_output_note_audience.sql` | 21 |
| [27](lookup/source-27.md) | `migrations/postgres/0204_raw_material_paddon_custody.sql` | `migrations/postgres/0225_item_cover_images.sql` | 21 |
| [28](lookup/source-28.md) | `migrations/postgres/0226_calculate_reuse_item_links.sql` | `src/core/admin/item_customer_policy.rs` | 21 |
| [29](lookup/source-29.md) | `src/core/admin/service/mutations/customers.rs` | `src/core/formula/scan_plan.rs` | 21 |
| [30](lookup/source-30.md) | `src/core/inventory_movements_parts/part_01.rs` | `src/core/production_map/catalog/service_parts/next_order_number.rs` | 21 |
| [31](lookup/source-31.md) | `src/core/production_map/catalog/service_parts/validate_and_normalize_map_apparatus.rs` | `src/core/production_map/progress_session/runs.rs` | 21 |
| [32](lookup/source-32.md) | `src/core/production_map/progress_session/service_completion.rs` | `src/core/production_map/queue/service_parts/snapshot_order_action_control.rs` | 21 |
| [33](lookup/source-33.md) | `src/core/production_map/queue/state.rs` | `src/core/qolip/product_information.rs` | 21 |
| [34](lookup/source-34.md) | `src/core/qolip/service_impl_parts/part_01.rs` | `src/core/warehouses_parts/part_01.rs` | 21 |
| [35](lookup/source-35.md) | `src/core/worker_groups.rs` | `src/db/postgres_factory_location.rs` | 21 |
| [36](lookup/source-36.md) | `src/db/postgres_gscale_receipt.rs` | `src/db/postgres_preparation/formula_live.rs` | 21 |
| [37](lookup/source-37.md) | `src/db/postgres_preparation/formula_orders.rs` | `src/db/postgres_preparation/production_journal.rs` | 21 |
| [38](lookup/source-38.md) | `src/db/postgres_preparation/production_journal.sql` | `src/db/postgres_production_map/lamination_settings.rs` | 21 |
| [39](lookup/source-39.md) | `src/db/postgres_production_map/layer_remainder.rs` | `src/db/postgres_production_map/paddon/print_lock.rs` | 21 |
| [40](lookup/source-40.md) | `src/db/postgres_production_map/paddon/receipts.rs` | `src/db/postgres_production_map/stage_execution.rs` | 21 |
| [41](lookup/source-41.md) | `src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs` | `src/db/postgres_qolip/paddons/archive.rs` | 21 |
| [42](lookup/source-42.md) | `src/db/postgres_qolip/product_information.rs` | `src/db/postgres_waste_bins/warehouse.rs` | 21 |
| [43](lookup/source-43.md) | `src/db/postgres_worker.rs` | `src/http/handlers/admin/production_maps/layer_roll_readings.rs` | 21 |
| [44](lookup/source-44.md) | `src/http/handlers/admin/production_maps/live_delta.rs` | `src/http/handlers/admin/production_maps/page_live_parts/sockets.rs` | 21 |
| [45](lookup/source-45.md) | `src/http/handlers/admin/production_maps/participants.rs` | `src/http/handlers/admin/production_maps/raw_materials_parts/scan_read.rs` | 21 |
| [46](lookup/source-46.md) | `src/http/handlers/admin/production_maps/re_pause.rs` | `src/http/handlers/admin/rezka_master.rs` | 21 |
| [47](lookup/source-47.md) | `src/http/handlers/admin/system/apparatus.rs` | `src/http/handlers/admin/warehouse_live.rs` | 21 |
| [48](lookup/source-48.md) | `src/http/handlers/admin/workers.rs` | `src/http/handlers/profile.rs` | 21 |
| [49](lookup/source-49.md) | `src/http/handlers/qolip/catalog.rs` | `src/http/router/mobile.rs` | 21 |
| [50](lookup/source-50.md) | `src/http/router/mobile/admin_route_parts/catalog.rs` | `src/telegram/store_alerts.rs` | 17 |
