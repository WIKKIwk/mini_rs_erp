# SQL · DB-118 – DB-130

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-118

`mini_qolip_set_names` · TABLE

- **Yaratish** [`migrations/postgres/0167_qolip_set_names.sql:3`](../../../migrations/postgres/0167_qolip_set_names.sql#L3) `mini_qolip_set_names` · [`PRIMARY KEY`:4](../../../migrations/postgres/0167_qolip_set_names.sql#L4) · [`REFERENCES`:4](../../../migrations/postgres/0167_qolip_set_names.sql#L4) · [`CHECK`:6](../../../migrations/postgres/0167_qolip_set_names.sql#L6)
- **O‘zgarishlar va indekslar** [`0167`:10](../../../migrations/postgres/0167_qolip_set_names.sql#L10)
- **INSERT** [`rename_set`:134](../../../src/db/postgres_qolip/management.rs#L134)
- **Bog‘liq kartalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## DB-119

`mini_qolip_set_products` · TABLE

- **Yaratish** [`migrations/postgres/0147_qolip_shared_sets.sql:85`](../../../migrations/postgres/0147_qolip_shared_sets.sql#L85) `mini_qolip_set_products` · [`REFERENCES`:86](../../../migrations/postgres/0147_qolip_shared_sets.sql#L86) · [`PRIMARY KEY`:93](../../../migrations/postgres/0147_qolip_shared_sets.sql#L93)
- **O‘zgarishlar va indekslar** [`0147`:95](../../../migrations/postgres/0147_qolip_shared_sets.sql#L95) · [`0154`:67](../../../migrations/postgres/0154_qolip_numeric_set_ids.sql#L67) · [`0165`:89](../../../migrations/postgres/0165_qolip_reworks.sql#L89) · [`0174`:93](../../../migrations/postgres/0174_qolip_storage_guards.sql#L93)
- **INSERT** [`reuse`:135](../../../src/db/postgres_qolip/shared_sets.rs#L135)
- **SELECT** [`transfer`:102](../../../src/db/postgres_qolip/product_transfer.rs#L102) · [`reuse`:140](../../../src/db/postgres_qolip/shared_sets.rs#L140)
- **Bog‘liq kartalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) · [BR-QOLIP-010](../rules/qolip.md#br-qolip-010)

## DB-120

`mini_qolip_sets` · TABLE

- **Yaratish** [`migrations/postgres/0137_qolip_set_integrity.sql:3`](../../../migrations/postgres/0137_qolip_set_integrity.sql#L3) `mini_qolip_sets` · [`PRIMARY KEY`:4](../../../migrations/postgres/0137_qolip_set_integrity.sql#L4) · [`CHECK`:4](../../../migrations/postgres/0137_qolip_set_integrity.sql#L4) · [`UNIQUE`:8](../../../migrations/postgres/0137_qolip_set_integrity.sql#L8)
- **O‘zgarishlar va indekslar** [`0137`:84](../../../migrations/postgres/0137_qolip_set_integrity.sql#L84) · [`0147`:2](../../../migrations/postgres/0147_qolip_shared_sets.sql#L2) · [`0152`:2](../../../migrations/postgres/0152_qolip_set_management.sql#L2) · [`0153`:6](../../../migrations/postgres/0153_qolip_set_codes.sql#L6) · [`0154`:168](../../../migrations/postgres/0154_qolip_numeric_set_ids.sql#L168) · [`0155`:7](../../../migrations/postgres/0155_qolip_standalone_sets.sql#L7) · [`0165`:91](../../../migrations/postgres/0165_qolip_reworks.sql#L91) · [`0174`:95](../../../migrations/postgres/0174_qolip_storage_guards.sql#L95)
- **SELECT** [`rename_set`:126](../../../src/db/postgres_qolip/management.rs#L126)
- **Bog‘liq kartalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## DB-121

`mini_qolip_start_settings` · TABLE

- **Yaratish** [`migrations/postgres/0168_qolip_start_settings.sql:1`](../../../migrations/postgres/0168_qolip_start_settings.sql#L1) `mini_qolip_start_settings` · [`PRIMARY KEY`:2](../../../migrations/postgres/0168_qolip_start_settings.sql#L2) · [`CHECK`:2](../../../migrations/postgres/0168_qolip_start_settings.sql#L2)
- **O‘zgarishlar va indekslar** [`0168`:11](../../../migrations/postgres/0168_qolip_start_settings.sql#L11)
- **SELECT** [`load`:8](../../../src/db/postgres_production_map/qolip_start_settings.rs#L8)
- **UPDATE** [`update`:32](../../../src/db/postgres_production_map/qolip_start_settings.rs#L32)
- **Bog‘liq kartalar** [BR-QOLIP-002](../rules/qolip.md#br-qolip-002)

## DB-122

`mini_qolip_storage_requests` · TABLE

- **Yaratish** [`migrations/postgres/0173_qolip_paddons.sql:43`](../../../migrations/postgres/0173_qolip_paddons.sql#L43) `mini_qolip_storage_requests` · [`PRIMARY KEY`:47](../../../migrations/postgres/0173_qolip_paddons.sql#L47)
- **O‘zgarishlar va indekslar** [`0173`:54](../../../migrations/postgres/0173_qolip_paddons.sql#L54)
- **INSERT** [`action`:71](../../../src/db/postgres_qolip/paddons/actions.rs#L71)
- **SELECT** [`action`:60](../../../src/db/postgres_qolip/paddons/actions.rs#L60)
- **Bog‘liq kartalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## DB-123

`mini_queue_action_events` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:286`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L286) `mini_queue_action_events` · [`PRIMARY KEY`:287](../../../migrations/postgres/0001_mini_erp_foundation.sql#L287) · [`CHECK`:301](../../../migrations/postgres/0001_mini_erp_foundation.sql#L301) · [`UNIQUE`:309](../../../migrations/postgres/0001_mini_erp_foundation.sql#L309)
- **O‘zgarishlar va indekslar** [`0001`:312](../../../migrations/postgres/0001_mini_erp_foundation.sql#L312) · [`0039`:5](../../../migrations/postgres/0039_rezka_roll_fanout.sql#L5) · [`0050`:4](../../../migrations/postgres/0050_roll_detached_status.sql#L4) · [`0060`:11](../../../migrations/postgres/0060_frozen_order_queue_state.sql#L11) · [`0062`:19](../../../migrations/postgres/0062_concurrency_idempotency_constraints.sql#L19) · [`0063`:19](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L19) · [`0065`:243](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L243) · [`0072`:16](../../../migrations/postgres/0072_canonical_identity_indexes.sql#L16) · [`0086`:1](../../../migrations/postgres/0086_rezka_merge_action.sql#L1) · [`0087`:1](../../../migrations/postgres/0087_queue_event_stage_identity.sql#L1) · [`0121`:6](../../../migrations/postgres/0121_print_preflight_order_status.sql#L6) · [`0146`:34](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L34)
- **DELETE** [`reset_all_orders`:251](../../../src/db/postgres_order_reset_parts/part_01.rs#L251)
- **INSERT** [`insert_queue_action_event_tx`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435)
- **SELECT** [`reset_all_orders`:368](../../../src/db/postgres_order_reset_parts/part_01.rs#L368) · [`execute`:192](../../../src/db/postgres_production_map/cancel_start.rs#L192) · [`load_completion_requests`:82](../../../src/db/postgres_production_map/completion/requests.rs#L82) · [`refresh_production_order_lifecycle_tx`:286](../../../src/db/postgres_production_map/lifecycle.rs#L286) · [`load_completed_queue_orders`:66](../../../src/db/postgres_production_map/order_query/helpers.rs#L66) · [`load_queue_action_logs_for_orders`:130](../../../src/db/postgres_production_map/order_query/helpers.rs#L130) · [`queue_action_event_replay_tx`:48](../../../src/db/postgres_production_map/queue/helpers.rs#L48) · [`insert_queue_action_event_tx`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`re_pause`:77](../../../src/db/postgres_production_map/re_pause.rs#L77) · [`execute`:38](../../../src/db/postgres_production_map/reactivation/reclose.rs#L38) · [`prepare`:154](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L154) · [`execute`:76](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L76) · [`execute`:98](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L98) · [`execute`:51](../../../src/db/postgres_production_map/temporary_pause.rs#L51)
- **UPDATE** [`resolve_completion_request_decision`:296](../../../src/db/postgres_production_map/completion/requests.rs#L296)
- **Bog‘liq kartalar** [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-004](../rules/run.md#br-run-004) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-RUN-008](../rules/run.md#br-run-008) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-005](../rules/close.md#br-close-005) · [BR-CLOSE-006](../rules/close.md#br-close-006) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-HISTORY-003](../rules/history.md#br-history-003) · [BR-HISTORY-012](../rules/history.md#br-history-012) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011)

## DB-124

`mini_queue_events` · TABLE

- **Yaratish** [`migrations/postgres/0133_queue_events_outbox.sql:5`](../../../migrations/postgres/0133_queue_events_outbox.sql#L5) `mini_queue_events` · [`PRIMARY KEY`:6](../../../migrations/postgres/0133_queue_events_outbox.sql#L6) · [`REFERENCES`:7](../../../migrations/postgres/0133_queue_events_outbox.sql#L7) · [`UNIQUE`:13](../../../migrations/postgres/0133_queue_events_outbox.sql#L13)
- **O‘zgarishlar va indekslar** [`0133`:16](../../../migrations/postgres/0133_queue_events_outbox.sql#L16)
- **INSERT** [`save_apparatus_sequence_tx`:454](../../../src/db/postgres_production_map/catalog/catalog.rs#L454) · [`commit_once`:172](../../../src/db/postgres_production_map/sequence_move.rs#L172)
- **SELECT** [`queue_events_replay`:164](../../../src/db/postgres_production_map_parts/maps.rs#L164)
- **Bog‘liq kartalar** [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-QUEUE-005](../rules/queue.md#br-queue-005) · [BR-MAP-010](../rules/map.md#br-map-010) · [BR-SYNC-005](../rules/sync.md#br-sync-005)

## DB-125

`mini_queue_reorder_commands` · TABLE

- **Yaratish** [`migrations/postgres/0132_queue_reorder_commands.sql:2`](../../../migrations/postgres/0132_queue_reorder_commands.sql#L2) `mini_queue_reorder_commands` · [`REFERENCES`:3](../../../migrations/postgres/0132_queue_reorder_commands.sql#L3) · [`CHECK`:6](../../../migrations/postgres/0132_queue_reorder_commands.sql#L6) · [`PRIMARY KEY`:10](../../../migrations/postgres/0132_queue_reorder_commands.sql#L10)
- **INSERT** [`commit_once`:196](../../../src/db/postgres_production_map/sequence_move.rs#L196)
- **SELECT** [`commit_once`:75](../../../src/db/postgres_production_map/sequence_move.rs#L75)
- **Bog‘liq kartalar** [BR-QUEUE-004](../rules/queue.md#br-queue-004)

## DB-126

`mini_queue_sequences` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:252`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L252) `mini_queue_sequences` · [`PRIMARY KEY`:253](../../../migrations/postgres/0001_mini_erp_foundation.sql#L253) · [`CHECK`:256](../../../migrations/postgres/0001_mini_erp_foundation.sql#L256)
- **O‘zgarishlar va indekslar** [`0063`:13](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L13) · [`0065`:237](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L237) · [`0066`:778](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L778) · [`0133`:3](../../../migrations/postgres/0133_queue_events_outbox.sql#L3)
- **INSERT** [`save_apparatus_sequence_tx`:444](../../../src/db/postgres_production_map/catalog/catalog.rs#L444) · [`commit_once`:156](../../../src/db/postgres_production_map/sequence_move.rs#L156)
- **SELECT** [`order_list_catalog_tx`:113](../../../src/db/postgres_preparation/orders.rs#L113) · [`load_apparatus_sequences`:384](../../../src/db/postgres_production_map/catalog/catalog.rs#L384) · [`validate_queue_action_event_transition_tx`:125](../../../src/db/postgres_production_map/queue/helpers.rs#L125) · [`commit_once`:108](../../../src/db/postgres_production_map/sequence_move.rs#L108) · [`validate_write_tx`:97](../../../src/db/postgres_production_map/temporary_pause.rs#L97) · [`lock_transfer_rows`:395](../../../src/db/postgres_production_map/transfer/helpers.rs#L395) · [`put_maps_with_sequences`:81](../../../src/db/postgres_production_map_parts/maps.rs#L81)
- **UPDATE** [`reset_all_orders`:270](../../../src/db/postgres_order_reset_parts/part_01.rs#L270) · [`delete_map_by_id`:345](../../../src/db/postgres_production_map/catalog/catalog.rs#L345) · [`apply_early_close_tx`:128](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L128)
- **Bog‘liq kartalar** [BR-QUEUE-001](../rules/queue.md#br-queue-001) · [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-QUEUE-005](../rules/queue.md#br-queue-005) · [BR-RUN-008](../rules/run.md#br-run-008) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-010](../rules/map.md#br-map-010) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-MAP-017](../rules/map.md#br-map-017) · [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-PREP-002](../rules/prep.md#br-prep-002)

## DB-127

`mini_queue_states` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:259`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L259) `mini_queue_states` · [`PRIMARY KEY`:264](../../../migrations/postgres/0001_mini_erp_foundation.sql#L264) · [`CHECK`:265](../../../migrations/postgres/0001_mini_erp_foundation.sql#L265)
- **O‘zgarishlar va indekslar** [`0001`:270](../../../migrations/postgres/0001_mini_erp_foundation.sql#L270) · [`0003`:167](../../../migrations/postgres/0003_erp_data_integrity.sql#L167) · [`0060`:5](../../../migrations/postgres/0060_frozen_order_queue_state.sql#L5) · [`0063`:15](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L15) · [`0065`:239](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L239) · [`0066`:780](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L780) · [`0121`:2](../../../migrations/postgres/0121_print_preflight_order_status.sql#L2) · [`0146`:38](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L38)
- **DELETE** [`reset_all_orders`:257](../../../src/db/postgres_order_reset_parts/part_01.rs#L257) · [`delete_map_by_id`:339](../../../src/db/postgres_production_map/catalog/catalog.rs#L339)
- **INSERT** [`put_queue_action_state_tx`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384)
- **SELECT** [`active_order_uses_item`:95](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L95) · [`save`:473](../../../src/db/postgres_mini_order/order_edit.rs#L473) · [`reset_all_orders`:366](../../../src/db/postgres_order_reset_parts/part_01.rs#L366) · [`order_list_catalog_tx`:171](../../../src/db/postgres_preparation/orders.rs#L171) · [`execute`:231](../../../src/db/postgres_production_map/cancel_start.rs#L231) · [`load_apparatus_queue_states`:508](../../../src/db/postgres_production_map/catalog/catalog.rs#L508) · [`refresh_production_order_lifecycle_tx`:270](../../../src/db/postgres_production_map/lifecycle.rs#L270) · [`save_order_control_state_tx`:14](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L14) · [`put_with_event`:91](../../../src/db/postgres_production_map/print_preflight.rs#L91) · [`update_with_event_checked`:178](../../../src/db/postgres_production_map/print_preflight.rs#L178) · [`blocks_return`:215](../../../src/db/postgres_production_map/qolip/returns.rs#L215) · [`validate_queue_action_event_transition_tx`:108](../../../src/db/postgres_production_map/queue/helpers.rs#L108) · [`re_pause`:105](../../../src/db/postgres_production_map/re_pause.rs#L105) · [`execute`:83](../../../src/db/postgres_production_map/reactivation/reclose.rs#L83) · [`prepare`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) · [`execute`:86](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L86) · [`commit_once`:118](../../../src/db/postgres_production_map/sequence_move.rs#L118) · [`execute`:69](../../../src/db/postgres_production_map/temporary_pause.rs#L69) · [`validate_write_tx`:105](../../../src/db/postgres_production_map/temporary_pause.rs#L105) · [`commit_apparatus_transfer`:204](../../../src/db/postgres_production_map/transfer/helpers.rs#L204) · [`use_worker_material`:114](../../../src/db/postgres_production_map/worker_material_use.rs#L114) · [`receive_raw_material_assignment`:184](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L184)
- **UPDATE** [`put_queue_action_state_tx`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372)
- **Bog‘liq kartalar** [BR-QUEUE-002](../rules/queue.md#br-queue-002) · [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-002](../rules/run.md#br-run-002) · [BR-RUN-003](../rules/run.md#br-run-003) · [BR-RUN-004](../rules/run.md#br-run-004) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-RUN-008](../rules/run.md#br-run-008) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-006](../rules/close.md#br-close-006) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-002](../rules/map.md#br-map-002) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-MAP-017](../rules/map.md#br-map-017) · [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## DB-128

`mini_quick_order_images` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:60`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L60) `mini_quick_order_images` · [`PRIMARY KEY`:68](../../../migrations/postgres/0001_mini_erp_foundation.sql#L68) · [`CHECK`:69](../../../migrations/postgres/0001_mini_erp_foundation.sql#L69)
- **O‘zgarishlar va indekslar** [`0225`:5](../../../migrations/postgres/0225_item_cover_images.sql#L5)
- **INSERT** [`save_image`:218](../../../src/db/postgres_calculate_order.rs#L218) · [`complete`:142](../../../src/db/postgres_production_map/pending_orders.rs#L142)
- **SELECT** [`get_image`:247](../../../src/db/postgres_calculate_order.rs#L247) · [`get_image_global`:283](../../../src/db/postgres_calculate_order.rs#L283)
- **Bog‘liq kartalar** [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-015](../rules/map.md#br-map-015) · [BR-HISTORY-013](../rules/history.md#br-history-013) · [BR-PLAN-004](../rules/plan.md#br-plan-004)

## DB-129

`mini_quick_order_templates` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:41`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L41) `mini_quick_order_templates` · [`PRIMARY KEY`:42](../../../migrations/postgres/0001_mini_erp_foundation.sql#L42) · [`CHECK`:53](../../../migrations/postgres/0001_mini_erp_foundation.sql#L53) · [`UNIQUE`:57](../../../migrations/postgres/0001_mini_erp_foundation.sql#L57)
- **O‘zgarishlar va indekslar** [`0001`:997](../../../migrations/postgres/0001_mini_erp_foundation.sql#L997) · [`0226`:4](../../../migrations/postgres/0226_calculate_reuse_item_links.sql#L4)
- **DELETE** [`delete`:195](../../../src/db/postgres_calculate_order.rs#L195)
- **INSERT** [`upsert_template_tx`:339](../../../src/db/postgres_calculate_order.rs#L339) · [`complete`:133](../../../src/db/postgres_production_map/pending_orders.rs#L133)
- **SELECT** [`image_id_for_order`:80](../../../src/db/postgres_calculate_order.rs#L80) · [`list`:108](../../../src/db/postgres_calculate_order.rs#L108) · [`get_image`:254](../../../src/db/postgres_calculate_order.rs#L254) · [`resolve_template_identity_tx`:8](../../../src/db/postgres_calculate_order_parts/resolve_template_identity_tx.rs#L8) · [`formula_orders`:33](../../../src/db/postgres_preparation/formula_orders.rs#L33) · [`order_list_catalog_tx`:157](../../../src/db/postgres_preparation/orders.rs#L157) · [`snapshot_inner`:318](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L318)
- **UPDATE** [`update_operational_item_projections`:335](../../../src/db/postgres_admin_catalog/helpers.rs#L335)
- **Bog‘liq kartalar** [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-015](../rules/map.md#br-map-015) · [BR-HISTORY-013](../rules/history.md#br-history-013) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-PLAN-003](../rules/plan.md#br-plan-003) · [BR-PLAN-004](../rules/plan.md#br-plan-004) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## DB-130

`mini_raw_material_assignments` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:489`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L489) `mini_raw_material_assignments` · [`PRIMARY KEY`:490](../../../migrations/postgres/0001_mini_erp_foundation.sql#L490) · [`CHECK`:497](../../../migrations/postgres/0001_mini_erp_foundation.sql#L497)
- **O‘zgarishlar va indekslar** [`0001`:504](../../../migrations/postgres/0001_mini_erp_foundation.sql#L504) · [`0003`:153](../../../migrations/postgres/0003_erp_data_integrity.sql#L153) · [`0062`:16](../../../migrations/postgres/0062_concurrency_idempotency_constraints.sql#L16) · [`0065`:292](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L292) · [`0146`:42](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L42) · [`0204`:82](../../../migrations/postgres/0204_raw_material_paddon_custody.sql#L82)
- **DELETE** [`reset_all_orders`:239](../../../src/db/postgres_order_reset_parts/part_01.rs#L239) · [`delete_raw_material_assignment`:270](../../../src/db/postgres_production_map/materials/rules.rs#L270) · [`split`:535](../../../src/db/postgres_raw_material_split.rs#L535)
- **INSERT** [`submit_stock_entry_draft`:133](../../../src/db/postgres_gscale_receipt_store.rs#L133) · [`record_layer_remainder_tx`:329](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L329) · [`save_raw_material_assignment_tx`:202](../../../src/db/postgres_production_map/materials/rules.rs#L202) · [`split`:525](../../../src/db/postgres_raw_material_split.rs#L525)
- **SELECT** [`active_order_uses_item`:73](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L73) · [`update_stock_entry`:41](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L41) · [`soft_delete_stock_entry`:172](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L172) · [`relocate`:216](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L216) · [`reset_all_orders`:382](../../../src/db/postgres_order_reset_parts/part_01.rs#L382) · [`legacy_rezka_layout`:32](../../../src/db/postgres_preparation/guided_rezka.rs#L32) · [`delete_owned_material`:338](../../../src/db/postgres_preparation/materials.rs#L338) · [`reverse_receipt`:281](../../../src/db/postgres_preparation_parts/create_material.rs#L281) · [`record_layer_remainder_tx`:329](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L329) · [`load_raw_material_assignments_scoped`:156](../../../src/db/postgres_production_map/materials/rules.rs#L156) · [`mark_raw_material_stock_in_use_tx`:353](../../../src/db/postgres_production_map/materials/stock.rs#L353) · [`execute`:102](../../../src/db/postgres_production_map/reactivation/reclose.rs#L102) · [`execute`:223](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L223) · [`validate_write_tx`:211](../../../src/db/postgres_production_map/temporary_pause.rs#L211) · [`use_worker_material`:136](../../../src/db/postgres_production_map/worker_material_use.rs#L136) · [`receive_raw_material_assignment`:228](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L228) · [`split`:376](../../../src/db/postgres_raw_material_split.rs#L376)
- **UPDATE** [`update_operational_item_projections`:279](../../../src/db/postgres_admin_catalog/helpers.rs#L279) · [`record_layer_remainder_tx`:303](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L303)
- **Bog‘liq kartalar** [BR-RUN-001](../rules/run.md#br-run-001) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-MATERIAL-001](../rules/material.md#br-material-001) · [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-MATERIAL-004](../rules/material.md#br-material-004) · [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-MATERIAL-010](../rules/material.md#br-material-010) · [BR-MATERIAL-011](../rules/material.md#br-material-011) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-SPLIT-002](../rules/split.md#br-split-002) · [BR-SPLIT-003](../rules/split.md#br-split-003) · [BR-SPLIT-004](../rules/split.md#br-split-004) · [BR-SPLIT-005](../rules/split.md#br-split-005) · [BR-BATCH-004](../rules/batch.md#br-batch-004) · [BR-BATCH-005](../rules/batch.md#br-batch-005) · [BR-BATCH-007](../rules/batch.md#br-batch-007) · [BR-STOCK-002](../rules/stock.md#br-stock-002) · [BR-STOCK-013](../rules/stock.md#br-stock-013) · [BR-STOCK-014](../rules/stock.md#br-stock-014) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)
