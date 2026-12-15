# SQL · DB-040 – DB-052

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-040

`mini_lamination_astatka_operations` · TABLE

- **Yaratish** [`migrations/postgres/0143_lamination_astatka_transaction.sql:4`](../../../migrations/postgres/0143_lamination_astatka_transaction.sql#L4) `mini_lamination_astatka_operations` · [`PRIMARY KEY`:5](../../../migrations/postgres/0143_lamination_astatka_transaction.sql#L5) · [`CHECK`:10](../../../migrations/postgres/0143_lamination_astatka_transaction.sql#L10) · [`UNIQUE`:15](../../../migrations/postgres/0143_lamination_astatka_transaction.sql#L15)
- **O‘zgarishlar va indekslar** [`0143`:19](../../../migrations/postgres/0143_lamination_astatka_transaction.sql#L19)
- **INSERT** [`commit_laminatsiya_astatka`:361](../../../src/db/postgres_production_map/lamination_astatka.rs#L361)
- **SELECT** [`commit_laminatsiya_astatka`:83](../../../src/db/postgres_production_map/lamination_astatka.rs#L83)
- **Bog‘liq kartalar** [BR-HISTORY-011](../rules/history.md#br-history-011)

## DB-041

`mini_lamination_settings` · TABLE

- **Yaratish** [`migrations/postgres/0163_lamination_settings.sql:1`](../../../migrations/postgres/0163_lamination_settings.sql#L1) `mini_lamination_settings` · [`PRIMARY KEY`:2](../../../migrations/postgres/0163_lamination_settings.sql#L2) · [`CHECK`:2](../../../migrations/postgres/0163_lamination_settings.sql#L2)
- **O‘zgarishlar va indekslar** [`0185`:3](../../../migrations/postgres/0185_lamination_remainder_label_settings.sql#L3)
- **UPDATE** [`update`:33](../../../src/db/postgres_production_map/lamination_settings.rs#L33)
- **Bog‘liq kartalar** [BR-MACHINE-005](../rules/machine.md#br-machine-005)

## DB-042

`mini_laminatsiya_astatka_reports` · TABLE

- **Yaratish** [`migrations/postgres/0040_laminatsiya_astatka_reports.sql:1`](../../../migrations/postgres/0040_laminatsiya_astatka_reports.sql#L1) `mini_laminatsiya_astatka_reports` · [`PRIMARY KEY`:2](../../../migrations/postgres/0040_laminatsiya_astatka_reports.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0040_laminatsiya_astatka_reports.sql#L3) · [`CHECK`:17](../../../migrations/postgres/0040_laminatsiya_astatka_reports.sql#L17)
- **O‘zgarishlar va indekslar** [`0040`:30](../../../migrations/postgres/0040_laminatsiya_astatka_reports.sql#L30) · [`0046`:9](../../../migrations/postgres/0046_production_progress_bobina.sql#L9) · [`0051`:104](../../../migrations/postgres/0051_quantity_precision.sql#L104) · [`0065`:294](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L294) · [`0068`:35](../../../migrations/postgres/0068_canonical_apparatus_fk_indexes.sql#L35) · [`0146`:46](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L46)
- **DELETE** [`reset_all_orders`:227](../../../src/db/postgres_order_reset_parts/part_01.rs#L227)
- **INSERT** [`put_laminatsiya_astatka_report_tx`:119](../../../src/db/postgres_production_map/astatka/helpers.rs#L119)
- **SELECT** [`create_reset_targets`:73](../../../src/db/postgres_order_reset_parts/part_02.rs#L73)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011)

## DB-043

`mini_layer_remainder_operations` · TABLE

- **Yaratish** [`migrations/postgres/0142_lamination_layer_remainder.sql:5`](../../../migrations/postgres/0142_lamination_layer_remainder.sql#L5) `mini_layer_remainder_operations` · [`PRIMARY KEY`:6](../../../migrations/postgres/0142_lamination_layer_remainder.sql#L6) · [`CHECK`:10](../../../migrations/postgres/0142_lamination_layer_remainder.sql#L10) · [`UNIQUE`:17](../../../migrations/postgres/0142_lamination_layer_remainder.sql#L17)
- **O‘zgarishlar va indekslar** [`0142`:21](../../../migrations/postgres/0142_lamination_layer_remainder.sql#L21) · [`0146`:50](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L50) · [`0186`:7](../../../migrations/postgres/0186_opening_wip_layer_remainders.sql#L7)
- **INSERT** [`record_layer_remainder_tx`:372](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L372)
- **SELECT** [`record_layer_remainder`:395](../../../src/db/postgres_production_map/layer_remainder.rs#L395) · [`execute`:99](../../../src/db/postgres_production_map/reactivation/reclose.rs#L99) · [`prepare`:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) · [`inputs_tx`:49](../../../src/db/postgres_production_map/stage_execution.rs#L49)
- **Bog‘liq kartalar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-MAP-012](../rules/map.md#br-map-012) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-HISTORY-011](../rules/history.md#br-history-011)

## DB-044

`mini_layer_roll_readings` · TABLE

- **Yaratish** [`migrations/postgres/0217_layer_roll_readings.sql:2`](../../../migrations/postgres/0217_layer_roll_readings.sql#L2) `mini_layer_roll_readings` · [`REFERENCES`:3](../../../migrations/postgres/0217_layer_roll_readings.sql#L3) · [`CHECK`:4](../../../migrations/postgres/0217_layer_roll_readings.sql#L4) · [`PRIMARY KEY`:14](../../../migrations/postgres/0217_layer_roll_readings.sql#L14)
- **O‘zgarishlar va indekslar** [`0217`:19](../../../migrations/postgres/0217_layer_roll_readings.sql#L19) · [`0218`:2](../../../migrations/postgres/0218_layer_roll_physical_inputs.sql#L2)
- **INSERT** [`layer_roll_journal`:395](../../../src/db/postgres_production_map/layer_roll_readings.rs#L395)
- **SELECT** [`can_finish_scanned_session_tx`:133](../../../src/db/postgres_production_map/cancel_start.rs#L133) · [`execute`:252](../../../src/db/postgres_production_map/cancel_start.rs#L252) · [`readings_tx`:171](../../../src/db/postgres_production_map/layer_roll_readings.rs#L171)
- **Bog‘liq kartalar** [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-MATERIAL-008](../rules/material.md#br-material-008)

## DB-045

`mini_material_link_requests` · TABLE

- **Yaratish** [`migrations/postgres/0114_material_link_requests.sql:7`](../../../migrations/postgres/0114_material_link_requests.sql#L7) `mini_material_link_requests` · [`PRIMARY KEY`:8](../../../migrations/postgres/0114_material_link_requests.sql#L8) · [`REFERENCES`:10](../../../migrations/postgres/0114_material_link_requests.sql#L10) · [`CHECK`:13](../../../migrations/postgres/0114_material_link_requests.sql#L13)
- **O‘zgarishlar va indekslar** [`0114`:21](../../../migrations/postgres/0114_material_link_requests.sql#L21)
- **INSERT** [`create`:201](../../../src/db/postgres_production_map/material_link_requests.rs#L201)
- **SELECT** [`create`:183](../../../src/db/postgres_production_map/material_link_requests.rs#L183)
- **UPDATE** [`save_tx`:434](../../../src/db/postgres_production_map/material_link_requests.rs#L434)
- **Bog‘liq kartalar** [BR-MATERIAL-006](../rules/material.md#br-material-006)

## DB-046

`mini_material_warehouse_receipts` · TABLE

- **Yaratish** [`migrations/postgres/0221_material_warehouse_versions.sql:4`](../../../migrations/postgres/0221_material_warehouse_versions.sql#L4) `mini_material_warehouse_receipts` · [`PRIMARY KEY`:9](../../../migrations/postgres/0221_material_warehouse_versions.sql#L9)
- **INSERT** [`update_owned_material_warehouses`:302](../../../src/db/postgres_preparation/materials.rs#L302)
- **SELECT** [`update_owned_material_warehouses`:159](../../../src/db/postgres_preparation/materials.rs#L159)
- **Bog‘liq kartalar** [BR-PREP-009](../rules/prep.md#br-prep-009)

## DB-047

`mini_opening_wip_batches` · TABLE

- **Yaratish** [`migrations/postgres/0079_opening_wip.sql:33`](../../../migrations/postgres/0079_opening_wip.sql#L33) `mini_opening_wip_batches` · [`PRIMARY KEY`:34](../../../migrations/postgres/0079_opening_wip.sql#L34) · [`REFERENCES`:35](../../../migrations/postgres/0079_opening_wip.sql#L35) · [`UNIQUE`:38](../../../migrations/postgres/0079_opening_wip.sql#L38) · [`CHECK`:51](../../../migrations/postgres/0079_opening_wip.sql#L51)
- **O‘zgarishlar va indekslar** [`0079`:75](../../../migrations/postgres/0079_opening_wip.sql#L75) · [`0080`:1](../../../migrations/postgres/0080_opening_wip_passport_metrics.sql#L1) · [`0084`:1](../../../migrations/postgres/0084_opening_wip_soft_delete.sql#L1) · [`0186`:2](../../../migrations/postgres/0186_opening_wip_layer_remainders.sql#L2)
- **DELETE** [`reset_all_orders`:308](../../../src/db/postgres_order_reset_parts/part_01.rs#L308)
- **INSERT** [`insert_opening_wip_batch_tx`:433](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L433)
- **SELECT** [`reset_all_orders`:378](../../../src/db/postgres_order_reset_parts/part_01.rs#L378) · [`load_opening_wip_batch_tx`:157](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L157) · [`delete_opening_wip_batch`:306](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L306) · [`validate_merge_session_transition_tx`:219](../../../src/db/postgres_production_map/queue/helpers.rs#L219) · [`prepare`:281](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L281) · [`inputs_tx`:72](../../../src/db/postgres_production_map/stage_execution.rs#L72) · [`validate_write_tx`:172](../../../src/db/postgres_production_map/temporary_pause.rs#L172)
- **UPDATE** [`restore`:297](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L297) · [`delete_opening_wip_batch`:378](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L378) · [`execute`:273](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L273) · [`commit_apparatus_transfer`:243](../../../src/db/postgres_production_map/transfer/helpers.rs#L243)
- **Bog‘liq kartalar** [BR-RUN-005](../rules/run.md#br-run-005) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MAP-012](../rules/map.md#br-map-012) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-WIP-002](../rules/wip.md#br-wip-002) · [BR-WIP-003](../rules/wip.md#br-wip-003) · [BR-WIP-004](../rules/wip.md#br-wip-004)

## DB-048

`mini_opening_wip_intakes` · TABLE

- **Yaratish** [`migrations/postgres/0079_opening_wip.sql:1`](../../../migrations/postgres/0079_opening_wip.sql#L1) `mini_opening_wip_intakes` · [`PRIMARY KEY`:2](../../../migrations/postgres/0079_opening_wip.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0079_opening_wip.sql#L3) · [`REFERENCES`:5](../../../migrations/postgres/0079_opening_wip.sql#L5) · [`CHECK`:18](../../../migrations/postgres/0079_opening_wip.sql#L18)
- **O‘zgarishlar va indekslar** [`0079`:72](../../../migrations/postgres/0079_opening_wip.sql#L72) · [`0081`:1](../../../migrations/postgres/0081_opening_wip_resume_stage.sql#L1) · [`0083`:1](../../../migrations/postgres/0083_opening_wip_source_contract.sql#L1)
- **DELETE** [`reset_all_orders`:314](../../../src/db/postgres_order_reset_parts/part_01.rs#L314)
- **INSERT** [`create_opening_wip`:227](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L227)
- **SELECT** [`reset_all_orders`:380](../../../src/db/postgres_order_reset_parts/part_01.rs#L380) · [`delete_opening_wip_batch`:322](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L322) · [`prepare`:298](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L298) · [`inputs_tx`:72](../../../src/db/postgres_production_map/stage_execution.rs#L72)
- **UPDATE** [`delete_opening_wip_batch`:404](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L404)
- **Bog‘liq kartalar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-012](../rules/map.md#br-map-012) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-WIP-002](../rules/wip.md#br-wip-002) · [BR-WIP-004](../rules/wip.md#br-wip-004)

## DB-049

`mini_order_control_states` · TABLE

- **Yaratish** [`migrations/postgres/0025_order_control_state.sql:1`](../../../migrations/postgres/0025_order_control_state.sql#L1) `mini_order_control_states` · [`PRIMARY KEY`:2](../../../migrations/postgres/0025_order_control_state.sql#L2) · [`REFERENCES`:3](../../../migrations/postgres/0025_order_control_state.sql#L3) · [`CHECK`:12](../../../migrations/postgres/0025_order_control_state.sql#L12)
- **O‘zgarishlar va indekslar** [`0025`:19](../../../migrations/postgres/0025_order_control_state.sql#L19) · [`0026`:30](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L30) · [`0130`:1](../../../migrations/postgres/0130_order_early_close.sql#L1) · [`0146`:52](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L52)
- **INSERT** [`save_order_control_state_tx`:66](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L66)
- **SELECT** [`create_reset_targets`:79](../../../src/db/postgres_order_reset_parts/part_02.rs#L79) · [`order_list_catalog_tx`:172](../../../src/db/postgres_preparation/orders.rs#L172) · [`execute`:234](../../../src/db/postgres_production_map/cancel_start.rs#L234) · [`delete_map_by_id`:320](../../../src/db/postgres_production_map/catalog/catalog.rs#L320) · [`commit_laminatsiya_astatka`:98](../../../src/db/postgres_production_map/lamination_astatka.rs#L98) · [`record_layer_remainder_tx`:102](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L102) · [`refresh_production_order_lifecycle_tx`:362](../../../src/db/postgres_production_map/lifecycle.rs#L362) · [`save_order_control_state_tx`:46](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L46) · [`blocks_return`:212](../../../src/db/postgres_production_map/qolip/returns.rs#L212) · [`validate_resume_checkpoint_tx`:33](../../../src/db/postgres_production_map/re_pause.rs#L33) · [`re_pause`:95](../../../src/db/postgres_production_map/re_pause.rs#L95) · [`execute`:81](../../../src/db/postgres_production_map/reactivation/reclose.rs#L81) · [`prepare`:35](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L35) · [`history_tx`:237](../../../src/db/postgres_production_map/scanned_wip.rs#L237) · [`commit_once`:125](../../../src/db/postgres_production_map/sequence_move.rs#L125) · [`commit_report_tx`:161](../../../src/db/postgres_production_map/stage_execution.rs#L161) · [`validate_write_tx`:147](../../../src/db/postgres_production_map/temporary_pause.rs#L147) · [`commit_apparatus_transfer`:207](../../../src/db/postgres_production_map/transfer/helpers.rs#L207) · [`use_worker_material`:102](../../../src/db/postgres_production_map/worker_material_use.rs#L102) · [`receive_raw_material_assignment`:205](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L205)
- **Bog‘liq kartalar** [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-MAP-017](../rules/map.md#br-map-017) · [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## DB-050

`mini_order_creation_receipts` · TABLE

- **Yaratish** [`migrations/postgres/0145_order_creation_receipts.sql:2`](../../../migrations/postgres/0145_order_creation_receipts.sql#L2) `mini_order_creation_receipts` · [`REFERENCES`:6](../../../migrations/postgres/0145_order_creation_receipts.sql#L6) · [`PRIMARY KEY`:9](../../../migrations/postgres/0145_order_creation_receipts.sql#L9)
- **O‘zgarishlar va indekslar** [`0183`:1](../../../migrations/postgres/0183_legacy_order_creator_lookup.sql#L1)
- **SELECT** [`mini_order_creation_receipts`:10](../../../src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql#L10)
- **Bog‘liq kartalar** [BR-PLAN-001](../rules/plan.md#br-plan-001)

## DB-051

`mini_order_document_numbers` · TABLE

- **Yaratish** [`migrations/postgres/0237_order_document_numbers.sql:1`](../../../migrations/postgres/0237_order_document_numbers.sql#L1) `mini_order_document_numbers` · [`PRIMARY KEY`:2](../../../migrations/postgres/0237_order_document_numbers.sql#L2) · [`REFERENCES`:2](../../../migrations/postgres/0237_order_document_numbers.sql#L2) · [`CHECK`:3](../../../migrations/postgres/0237_order_document_numbers.sql#L3)
- **O‘zgarishlar va indekslar** [`0239`:1](../../../migrations/postgres/0239_order_document_number_page_revision.sql#L1)
- **INSERT** [`save_tx`:67](../../../src/db/postgres_mini_order/document_number.rs#L67)
- **SELECT** [`order_document_numbers`:467](../../../src/db/postgres_mini_order.rs#L467) · [`read`:14](../../../src/db/postgres_mini_order/document_number.rs#L14)
- **Bog‘liq kartalar** [BR-MAP-008](../rules/map.md#br-map-008) · [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-HISTORY-012](../rules/history.md#br-history-012)

## DB-052

`mini_order_freeze_chat_outbox` · TABLE

- **Yaratish** [`migrations/postgres/0026_order_freeze_request_chat_cards.sql:37`](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L37) `mini_order_freeze_chat_outbox` · [`PRIMARY KEY`:38](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L38) · [`UNIQUE`:39](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L39) · [`REFERENCES`:41](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L41) · [`CHECK`:49](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L49)
- **O‘zgarishlar va indekslar** [`0026`:52](../../../migrations/postgres/0026_order_freeze_request_chat_cards.sql#L52) · [`0105`:29](../../../migrations/postgres/0105_chat_delivery_recovery.sql#L29)
- **INSERT** [`save_freeze_request_tx`:263](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L263)
- **SELECT** [`load_order_freeze_requests_for_audit`:324](../../../src/db/postgres_production_map/order_control/helpers.rs#L324)
- **Bog‘liq kartalar** [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-HISTORY-004](../rules/history.md#br-history-004)
