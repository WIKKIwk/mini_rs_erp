# SQL · DB-053 – DB-065

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-053

`mini_order_freeze_requests` · TABLE

- **Yaratish** [`migrations/postgres/0026_order_freeze_request_chat_cards.sql:1`](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L1) `mini_order_freeze_requests` · [`PRIMARY KEY`:2](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L2) · [`REFERENCES`:4](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L4) · [`CHECK`:19](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L19)
- **O‘zgarishlar va indekslar** [`0026`:34](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L34) · [`0066`:202](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L202) · [`0124`:4](../../../migrations/postgres/0124_allow_sessionless_preflight_freeze_targets.sql#L4) · [`0162`:31](../../../migrations/postgres/0162_stage_order_controls.sql#L31)
- **INSERT** [`save_freeze_request_tx`:218](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L218)
- **SELECT** [`create_reset_targets`:81](../../../src/db/postgres_order_reset_parts/part_02.rs#L81) · [`load_order_freeze_requests_for_audit`:323](../../../src/db/postgres_production_map/order_control/helpers.rs#L323) · [`save_freeze_request_tx`:192](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L192)
- **Bog‘liq kartalar** [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-HISTORY-004](../rules/history.md#br-history-004)

## DB-054

`mini_order_page_revision` · TABLE

- **Yaratish** [`migrations/postgres/0220_order_page_revision.sql:3`](../../../migrations/postgres/0220_order_page_revision.sql#L3) `mini_order_page_revision` · [`PRIMARY KEY`:4](../../../migrations/postgres/0220_order_page_revision.sql#L4)
- **SELECT** [`order_page_stamp`:168](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L168)
- **Bog‘liq kartalar** [BR-SYNC-010](../rules/sync.md#br-sync-010)

## DB-055

`mini_order_print_side_preferences` · TABLE

- **Yaratish** [`migrations/postgres/0194_order_print_side_preferences.sql:1`](../../../migrations/postgres/0194_order_print_side_preferences.sql#L1) `mini_order_print_side_preferences` · [`PRIMARY KEY`:2](../../../migrations/postgres/0194_order_print_side_preferences.sql#L2)
- **INSERT** [`remember_print_side`:93](../../../src/db/postgres_mini_order.rs#L93)
- **SELECT** [`print_side_preference`:111](../../../src/db/postgres_mini_order.rs#L111)
- **Bog‘liq kartalar** [BR-PLAN-009](../rules/plan.md#br-plan-009)

## DB-056

`mini_order_products` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:24`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L24) `mini_order_products` · [`PRIMARY KEY`:25](../../../migrations/postgres/0001_mini_erp_foundation.sql#L25) · [`REFERENCES`:26](../../../migrations/postgres/0001_mini_erp_foundation.sql#L26) · [`CHECK`:38](../../../migrations/postgres/0001_mini_erp_foundation.sql#L38)
- **O‘zgarishlar va indekslar** [`0002`:13](../../../migrations/postgres/0002_order_integrity.sql#L13) · [`0031`:1](../../../migrations/postgres/0031_dynamic_order_layers.sql#L1)
- **DELETE** [`save_order_tx_inner`:114](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L114) · [`reset_all_orders`:320](../../../src/db/postgres_order_reset_parts/part_01.rs#L320)
- **INSERT** [`save_order_tx_inner`:123](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L123)
- **SELECT** [`active_order_uses_item`:51](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L51) · [`reset_all_orders`:364](../../../src/db/postgres_order_reset_parts/part_01.rs#L364) · [`formula_orders`:20](../../../src/db/postgres_preparation/formula_orders.rs#L20) · [`delete_owned_material`:340](../../../src/db/postgres_preparation/materials.rs#L340) · [`order_list_catalog_tx`:146](../../../src/db/postgres_preparation/orders.rs#L146) · [`snapshot_inner`:304](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L304)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-PLAN-009](../rules/plan.md#br-plan-009) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## DB-057

`mini_order_progress_events` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:339`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L339) `mini_order_progress_events` · [`PRIMARY KEY`:340](../../../migrations/postgres/0001_mini_erp_foundation.sql#L340) · [`CHECK`:365](../../../migrations/postgres/0001_mini_erp_foundation.sql#L365) · [`UNIQUE`:371](../../../migrations/postgres/0001_mini_erp_foundation.sql#L371)
- **O‘zgarishlar va indekslar** [`0001`:428](../../../migrations/postgres/0001_mini_erp_foundation.sql#L428) · [`0003`:62](../../../migrations/postgres/0003_erp_data_integrity.sql#L62) · [`0039`:11](../../../migrations/postgres/0039_rezka_roll_fanout.sql#L11) · [`0043`:4](../../../migrations/postgres/0043_rezka_progress_diameter.sql#L4) · [`0046`:4](../../../migrations/postgres/0046_production_progress_bobina.sql#L4) · [`0050`:16](../../../migrations/postgres/0050_roll_detached_status.sql#L16) · [`0051`:44](../../../migrations/postgres/0051_quantity_precision.sql#L44) · [`0060`:33](../../../migrations/postgres/0060_frozen_order_queue_state.sql#L33) · [`0063`:23](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L23) · [`0065`:247](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L247) · [`0086`:10](../../../migrations/postgres/0086_rezka_merge_action.sql#L10) · [`0146`:36](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L36)
- **DELETE** [`reset_all_orders`:284](../../../src/db/postgres_order_reset_parts/part_01.rs#L284)
- **INSERT** [`put_order_progress_event_tx`:192](../../../src/db/postgres_production_map/progress/helpers.rs#L192)
- **SELECT** [`reset_all_orders`:374](../../../src/db/postgres_order_reset_parts/part_01.rs#L374) · [`execute`:253](../../../src/db/postgres_production_map/cancel_start.rs#L253) · [`delete_opening_wip_batch`:360](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L360) · [`execute`:91](../../../src/db/postgres_production_map/reactivation/reclose.rs#L91) · [`prepare`:210](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L210) · [`after_claim_tx`:137](../../../src/db/postgres_production_map/scanned_wip.rs#L137) · [`history_tx`:222](../../../src/db/postgres_production_map/scanned_wip.rs#L222)
- **Bog‘liq kartalar** [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-WIP-004](../rules/wip.md#br-wip-004) · [BR-REZKA-002](../rules/rezka.md#br-rezka-002) · [BR-REZKA-004](../rules/rezka.md#br-rezka-004) · [BR-CALC-005](../rules/calc.md#br-calc-005)

## DB-058

`mini_order_run_sessions` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:322`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L322) `mini_order_run_sessions` · [`PRIMARY KEY`:323](../../../migrations/postgres/0001_mini_erp_foundation.sql#L323) · [`CHECK`:333](../../../migrations/postgres/0001_mini_erp_foundation.sql#L333)
- **O‘zgarishlar va indekslar** [`0001`:1195](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1195) · [`0003`:161](../../../migrations/postgres/0003_erp_data_integrity.sql#L161) · [`0050`:10](../../../migrations/postgres/0050_roll_detached_status.sql#L10) · [`0060`:27](../../../migrations/postgres/0060_frozen_order_queue_state.sql#L27) · [`0063`:21](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L21) · [`0065`:245](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L245) · [`0066`:772](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L772) · [`0071`:27](../../../migrations/postgres/0071_qolip_lock_ownership.sql#L27) · [`0088`:1](../../../migrations/postgres/0088_order_run_session_stage_identity.sql#L1) · [`0146`:10](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L10) · [`0174`:118](../../../migrations/postgres/0174_qolip_storage_guards.sql#L118) · [`0217`:39](../../../migrations/postgres/0217_layer_roll_readings.sql#L39)
- **DELETE** [`reset_all_orders`:278](../../../src/db/postgres_order_reset_parts/part_01.rs#L278) · [`finish_scanned_session_tx`:168](../../../src/db/postgres_production_map/cancel_start.rs#L168) · [`execute`:306](../../../src/db/postgres_production_map/cancel_start.rs#L306)
- **INSERT** [`put_order_run_session_tx`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128)
- **SELECT** [`active_order_uses_item`:83](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L83) · [`reset_all_orders`:372](../../../src/db/postgres_order_reset_parts/part_01.rs#L372) · [`order_list_catalog_tx`:170](../../../src/db/postgres_preparation/orders.rs#L170) · [`execute`:214](../../../src/db/postgres_production_map/cancel_start.rs#L214) · [`before_start_tx`:154](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L154) · [`put_apparatus_schedule_reservation`:192](../../../src/db/postgres_production_map/capacity/helpers.rs#L192) · [`commit_laminatsiya_astatka`:108](../../../src/db/postgres_production_map/lamination_astatka.rs#L108) · [`record_layer_remainder`:404](../../../src/db/postgres_production_map/layer_remainder.rs#L404) · [`readings_tx`:171](../../../src/db/postgres_production_map/layer_roll_readings.rs#L171) · [`refresh_production_order_lifecycle_tx`:335](../../../src/db/postgres_production_map/lifecycle.rs#L335) · [`delete_opening_wip_batch`:355](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L355) · [`save_order_control_state_tx`:13](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L13) · [`load_order_run_sessions_for_orders`:445](../../../src/db/postgres_production_map/order_query/helpers.rs#L445) · [`load_order_run_sessions_for_audit`:473](../../../src/db/postgres_production_map/order_query/helpers.rs#L473) · [`put_order_run_session_tx`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`correct_progress_batch`:357](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L357) · [`validate_returned_qolip_resume_tx`:66](../../../src/db/postgres_production_map/qolip/returns.rs#L66) · [`reject_qolip_in_use_tx`:209](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L209) · [`validate_merge_session_transition_tx`:156](../../../src/db/postgres_production_map/queue/helpers.rs#L156) · [`prepare`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) · [`sessions_tx`:19](../../../src/db/postgres_production_map/stage_execution.rs#L19) · [`validate_wip_route_claim_tx`:18](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L18) · [`receive_assigned_material_tx`:238](../../../src/db/postgres_production_map/worker_material_use.rs#L238) · [`apply_queue_progress_tx`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) · [`save_checkout_tx`:37](../../../src/db/postgres_qolip/checkouts.rs#L37) · [`capture_session_cycles_tx`:138](../../../src/db/postgres_qolip/mileage.rs#L138) · [`reject_in_use`:233](../../../src/db/postgres_qolip/product_transfer.rs#L233)
- **UPDATE** [`correct_progress_batch`:369](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L369) · [`release_returned_qolips_tx`:350](../../../src/db/postgres_production_map/qolip/returns.rs#L350) · [`receive_assigned_material_tx`:271](../../../src/db/postgres_production_map/worker_material_use.rs#L271)
- **Bog‘liq kartalar** [BR-QUEUE-007](../rules/queue.md#br-queue-007) · [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-004](../rules/run.md#br-run-004) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-PAUSE-008](../rules/pause.md#br-pause-008) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-WIP-004](../rules/wip.md#br-wip-004) · [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-QR-002](../rules/qr.md#br-qr-002) · [BR-QR-003](../rules/qr.md#br-qr-003) · [BR-REZKA-001](../rules/rezka.md#br-rezka-001) · [BR-REZKA-002](../rules/rezka.md#br-rezka-002) · [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-MATERIAL-008](../rules/material.md#br-material-008) · [BR-HISTORY-003](../rules/history.md#br-history-003) · [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011) · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) · [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) · [BR-SYNC-006](../rules/sync.md#br-sync-006) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## DB-059

`mini_orders` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:1`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1) `mini_orders` · [`PRIMARY KEY`:2](../../../migrations/postgres/0001_mini_erp_foundation.sql#L2) · [`CHECK`:15](../../../migrations/postgres/0001_mini_erp_foundation.sql#L15) · [`UNIQUE`:20](../../../migrations/postgres/0001_mini_erp_foundation.sql#L20)
- **O‘zgarishlar va indekslar** [`0001`:995](../../../migrations/postgres/0001_mini_erp_foundation.sql#L995) · [`0003`:34](../../../migrations/postgres/0003_erp_data_integrity.sql#L34) · [`0051`:20](../../../migrations/postgres/0051_quantity_precision.sql#L20) · [`0112`:1](../../../migrations/postgres/0112_opened_order_edit.sql#L1) · [`0226`:2](../../../migrations/postgres/0226_calculate_reuse_item_links.sql#L2)
- **DELETE** [`reset_all_orders`:334](../../../src/db/postgres_order_reset_parts/part_01.rs#L334) · [`delete_map_by_id`:368](../../../src/db/postgres_production_map/catalog/catalog.rs#L368)
- **INSERT** [`save_order_tx_inner`:48](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L48)
- **SELECT** [`active_order_uses_item`:43](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L43) · [`mini_orders`:4](../../../src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql#L4) · [`print_side_preference`:124](../../../src/db/postgres_mini_order.rs#L124) · [`reset_all_orders`:73](../../../src/db/postgres_order_reset_parts/part_01.rs#L73) · [`delete_owned_material`:339](../../../src/db/postgres_preparation/materials.rs#L339) · [`mini_orders`:142](../../../src/db/postgres_preparation/production_journal.sql#L142) · [`runtime_estimate_tx`:225](../../../src/db/postgres_production_map/layer_roll_readings.rs#L225) · [`set_order_print_side`:12](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L12)
- **UPDATE** [`save`:485](../../../src/db/postgres_mini_order/order_edit.rs#L485) · [`save_order_tx_inner`:97](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L97)
- **Bog‘liq kartalar** [BR-MACHINE-004](../rules/machine.md#br-machine-004) · [BR-MAP-002](../rules/map.md#br-map-002) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-MAP-017](../rules/map.md#br-map-017) · [BR-CALC-003](../rules/calc.md#br-calc-003) · [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-SYNC-009](../rules/sync.md#br-sync-009) · [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-PLAN-009](../rules/plan.md#br-plan-009) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## DB-060

`mini_paddon_items` · TABLE

- **Yaratish** [`migrations/postgres/0044_paddons.sql:17`](../../../migrations/postgres/0044_paddons.sql#L17) `mini_paddon_items` · [`PRIMARY KEY`:18](../../../migrations/postgres/0044_paddons.sql#L18) · [`REFERENCES`:19](../../../migrations/postgres/0044_paddons.sql#L19) · [`CHECK`:27](../../../migrations/postgres/0044_paddons.sql#L27)
- **O‘zgarishlar va indekslar** [`0044`:31](../../../migrations/postgres/0044_paddons.sql#L31)
- **DELETE** [`reset_all_orders`:290](../../../src/db/postgres_order_reset_parts/part_01.rs#L290)
- **INSERT** [`add_paddon_items_with_scope`:413](../../../src/db/postgres_production_map/paddon/helpers.rs#L413) · [`transfer`:110](../../../src/db/postgres_production_map/paddon/transfer.rs#L110)
- **SELECT** [`create_reset_targets`:116](../../../src/db/postgres_order_reset_parts/part_02.rs#L116) · [`delete_paddon`:27](../../../src/db/postgres_production_map/paddon/delete.rs#L27) · [`add_paddon_items_with_scope`:390](../../../src/db/postgres_production_map/paddon/helpers.rs#L390) · [`commit`:92](../../../src/db/postgres_production_map/paddon/receipts.rs#L92) · [`transfer`:95](../../../src/db/postgres_production_map/paddon/transfer.rs#L95) · [`prepare`:233](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L233)
- **UPDATE** [`remove_paddon_items`:36](../../../src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs#L36) · [`transfer`:107](../../../src/db/postgres_production_map/paddon/transfer.rs#L107)
- **Bog‘liq kartalar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-PADDON-004](../rules/paddon.md#br-paddon-004) · [BR-PADDON-005](../rules/paddon.md#br-paddon-005) · [BR-PADDON-010](../rules/paddon.md#br-paddon-010)

## DB-061

`mini_paddon_management_settings` · TABLE

- **Yaratish** [`migrations/postgres/0140_paddon_management_settings.sql:1`](../../../migrations/postgres/0140_paddon_management_settings.sql#L1) `mini_paddon_management_settings` · [`PRIMARY KEY`:2](../../../migrations/postgres/0140_paddon_management_settings.sql#L2) · [`CHECK`:2](../../../migrations/postgres/0140_paddon_management_settings.sql#L2)
- **O‘zgarishlar va indekslar** [`0141`:1](../../../migrations/postgres/0141_paddon_worker_visibility.sql#L1)
- **SELECT** [`add_paddon_items_with_scope`:366](../../../src/db/postgres_production_map/paddon/helpers.rs#L366) · [`transfer`:27](../../../src/db/postgres_production_map/paddon/transfer.rs#L27)
- **UPDATE** [`update`:32](../../../src/db/postgres_production_map/paddon/management.rs#L32)
- **Bog‘liq kartalar** [BR-PADDON-002](../rules/paddon.md#br-paddon-002) · [BR-PADDON-004](../rules/paddon.md#br-paddon-004) · [BR-PADDON-005](../rules/paddon.md#br-paddon-005)

## DB-062

`mini_paddon_print_successors` · TABLE

- **Yaratish** [`migrations/postgres/0139_paddon_print_lock.sql:7`](../../../migrations/postgres/0139_paddon_print_lock.sql#L7) `mini_paddon_print_successors` · [`REFERENCES`:8](../../../migrations/postgres/0139_paddon_print_lock.sql#L8) · [`PRIMARY KEY`:13](../../../migrations/postgres/0139_paddon_print_lock.sql#L13)
- **DELETE** [`unlock`:63](../../../src/db/postgres_production_map/paddon/print_lock.rs#L63)
- **INSERT** [`successor`:166](../../../src/db/postgres_production_map/paddon/print_lock.rs#L166)
- **SELECT** [`successor`:143](../../../src/db/postgres_production_map/paddon/print_lock.rs#L143)
- **Bog‘liq kartalar** [BR-PADDON-007](../rules/paddon.md#br-paddon-007) · [BR-PADDON-008](../rules/paddon.md#br-paddon-008)

## DB-063

`mini_paddon_receipt_lines` · TABLE

- **Yaratish** [`migrations/postgres/0118_paddon_receipt_line_ledger.sql:17`](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L17) `mini_paddon_receipt_lines` · [`PRIMARY KEY`:18](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L18) · [`REFERENCES`:19](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L19) · [`CHECK`:33](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L33) · [`UNIQUE`:45](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L45)
- **O‘zgarishlar va indekslar** [`0118`:49](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L49)
- **INSERT** [`insert_paddon_receipt_lines`:236](../../../src/db/postgres_production_map/paddon/receipts.rs#L236)
- **SELECT** [`delete_paddon`:28](../../../src/db/postgres_production_map/paddon/delete.rs#L28) · [`prepare`:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) · [`warehouse_stock_rolls`:421](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L421)
- **Bog‘liq kartalar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-PADDON-010](../rules/paddon.md#br-paddon-010) · [BR-STOCK-009](../rules/stock.md#br-stock-009)

## DB-064

`mini_paddon_sequence` · TABLE

- **Yaratish** [`migrations/postgres/0045_paddon_sequence_and_package_shape.sql:4`](../../../migrations/postgres/0045_paddon_sequence_and_package_shape.sql#L4) `mini_paddon_sequence` · [`PRIMARY KEY`:5](../../../migrations/postgres/0045_paddon_sequence_and_package_shape.sql#L5) · [`CHECK`:7](../../../migrations/postgres/0045_paddon_sequence_and_package_shape.sql#L7)
- **UPDATE** [`create_paddon_tx`:253](../../../src/db/postgres_production_map/paddon/helpers.rs#L253)
- **Bog‘liq kartalar** [BR-PADDON-001](../rules/paddon.md#br-paddon-001)

## DB-065

`mini_paddons` · TABLE

- **Yaratish** [`migrations/postgres/0044_paddons.sql:1`](../../../migrations/postgres/0044_paddons.sql#L1) `mini_paddons` · [`PRIMARY KEY`:2](../../../migrations/postgres/0044_paddons.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0044_paddons.sql#L3) · [`CHECK`:12](../../../migrations/postgres/0044_paddons.sql#L12)
- **O‘zgarishlar va indekslar** [`0044`:35](../../../migrations/postgres/0044_paddons.sql#L35) · [`0045`:50](../../../migrations/postgres/0045_paddon_sequence_and_package_shape.sql#L50) · [`0096`:2](../../../migrations/postgres/0096_paddon_receipts.sql#L2) · [`0139`:1](../../../migrations/postgres/0139_paddon_print_lock.sql#L1) · [`0141`:4](../../../migrations/postgres/0141_paddon_worker_visibility.sql#L4) · [`0161`:3](../../../migrations/postgres/0161_paddon_apparatus_scope.sql#L3)
- **DELETE** [`reset_all_orders`:296](../../../src/db/postgres_order_reset_parts/part_01.rs#L296) · [`delete_paddon`:45](../../../src/db/postgres_production_map/paddon/delete.rs#L45)
- **INSERT** [`create_paddon_tx`:258](../../../src/db/postgres_production_map/paddon/helpers.rs#L258)
- **SELECT** [`save`:74](../../../src/db/postgres_production_map/paddon/active.rs#L74) · [`delete_paddon`:14](../../../src/db/postgres_production_map/paddon/delete.rs#L14) · [`move_items`:87](../../../src/db/postgres_production_map/paddon/movement.rs#L87) · [`unlock`:49](../../../src/db/postgres_production_map/paddon/print_lock.rs#L49) · [`confirm`:88](../../../src/db/postgres_production_map/paddon/print_lock.rs#L88) · [`successor`:132](../../../src/db/postgres_production_map/paddon/print_lock.rs#L132) · [`commit`:80](../../../src/db/postgres_production_map/paddon/receipts.rs#L80) · [`transfer`:37](../../../src/db/postgres_production_map/paddon/transfer.rs#L37) · [`prepare`:233](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L233)
- **UPDATE** [`add_paddon_items_with_scope`:435](../../../src/db/postgres_production_map/paddon/helpers.rs#L435) · [`unlock`:59](../../../src/db/postgres_production_map/paddon/print_lock.rs#L59) · [`confirm`:100](../../../src/db/postgres_production_map/paddon/print_lock.rs#L100) · [`commit`:124](../../../src/db/postgres_production_map/paddon/receipts.rs#L124) · [`transfer`:115](../../../src/db/postgres_production_map/paddon/transfer.rs#L115)
- **Bog‘liq kartalar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-PADDON-003](../rules/paddon.md#br-paddon-003) · [BR-PADDON-004](../rules/paddon.md#br-paddon-004) · [BR-PADDON-005](../rules/paddon.md#br-paddon-005) · [BR-PADDON-006](../rules/paddon.md#br-paddon-006) · [BR-PADDON-007](../rules/paddon.md#br-paddon-007) · [BR-PADDON-008](../rules/paddon.md#br-paddon-008) · [BR-PADDON-010](../rules/paddon.md#br-paddon-010)
