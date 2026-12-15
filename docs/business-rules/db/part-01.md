# SQL · DB-001 – DB-013

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-001

`mini_active_rezka_paddons` · TABLE

- **Yaratish** [`migrations/postgres/0125_active_rezka_paddon.sql:1`](../../../migrations/postgres/0125_active_rezka_paddon.sql#L1) `mini_active_rezka_paddons` · [`CHECK`:2](../../../migrations/postgres/0125_active_rezka_paddon.sql#L2) · [`REFERENCES`:5](../../../migrations/postgres/0125_active_rezka_paddon.sql#L5) · [`PRIMARY KEY`:7](../../../migrations/postgres/0125_active_rezka_paddon.sql#L7)
- **INSERT** [`save`:91](../../../src/db/postgres_production_map/paddon/active.rs#L91) · [`successor`:171](../../../src/db/postgres_production_map/paddon/print_lock.rs#L171)
- **SELECT** [`confirm`:96](../../../src/db/postgres_production_map/paddon/print_lock.rs#L96)
- **UPDATE** [`confirm`:105](../../../src/db/postgres_production_map/paddon/print_lock.rs#L105)
- **Bog‘liq kartalar** [BR-PADDON-003](../rules/paddon.md#br-paddon-003) · [BR-PADDON-006](../rules/paddon.md#br-paddon-006) · [BR-PADDON-007](../rules/paddon.md#br-paddon-007)

## DB-002

`mini_apparatus` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:189`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L189) `mini_apparatus` · [`PRIMARY KEY`:190](../../../migrations/postgres/0001_mini_erp_foundation.sql#L190) · [`REFERENCES`:191](../../../migrations/postgres/0001_mini_erp_foundation.sql#L191) · [`CHECK`:198](../../../migrations/postgres/0001_mini_erp_foundation.sql#L198) · [`UNIQUE`:199](../../../migrations/postgres/0001_mini_erp_foundation.sql#L199)
- **O‘zgarishlar va indekslar** [`0001`:1175](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1175) · [`0002`:1](../../../migrations/postgres/0002_order_integrity.sql#L1) · [`0055`:1](../../../migrations/postgres/0055_apparatus_capacity_identity.sql#L1) · [`0062`:6](../../../migrations/postgres/0062_concurrency_idempotency_constraints.sql#L6) · [`0063`:44](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L44) · [`0065`:1480](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L1480) · [`0066`:792](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L792) · [`0067`:185](../../../migrations/postgres/0067_canonical_apparatus_payload_invariant.sql#L185) · [`0069`:135](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L135) · [`0070`:66](../../../migrations/postgres/0070_canonical_apparatus_clean_cutover.sql#L66) · [`0072`:6](../../../migrations/postgres/0072_canonical_identity_indexes.sql#L6)
- **INSERT** [`write_runtime_projection`:28](../../../src/db/postgres_canonical_apparatus/projections.rs#L28)
- **SELECT** [`put_laminatsiya_astatka_report_tx`:138](../../../src/db/postgres_production_map/astatka/helpers.rs#L138) · [`put_rezka_astatka_report_tx`:272](../../../src/db/postgres_production_map/astatka/helpers.rs#L272) · [`reservations`:103](../../../src/db/postgres_production_map/capacity/helpers.rs#L103) · [`save_apparatus_sequence_tx`:446](../../../src/db/postgres_production_map/catalog/catalog.rs#L446) · [`commit_laminatsiya_astatka`:176](../../../src/db/postgres_production_map/lamination_astatka.rs#L176) · [`load_raw_material_assignments_scoped`:160](../../../src/db/postgres_production_map/materials/rules.rs#L160) · [`delete_raw_material_assignment`:276](../../../src/db/postgres_production_map/materials/rules.rs#L276) · [`save_freeze_request_tx`:226](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L226) · [`put_order_run_session_tx`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) · [`put_order_progress_event_tx`:201](../../../src/db/postgres_production_map/progress/helpers.rs#L201) · [`put_order_progress_batch_tx`:41](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L41) · [`validate_returned_qolip_resume_tx`:67](../../../src/db/postgres_production_map/qolip/returns.rs#L67) · [`blocks_return`:210](../../../src/db/postgres_production_map/qolip/returns.rs#L210) · [`put_queue_action_state_tx`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) · [`insert_queue_action_event_tx`:438](../../../src/db/postgres_production_map/queue/helpers.rs#L438) · [`prepare`:14](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L14) · [`commit_once`:157](../../../src/db/postgres_production_map/sequence_move.rs#L157) · [`load_apparatus_transfers_for_audit`:64](../../../src/db/postgres_production_map/transfer/helpers.rs#L64) · [`commit_apparatus_transfer`:137](../../../src/db/postgres_production_map/transfer/helpers.rs#L137) · [`commit`:116](../../../src/db/postgres_production_map/warehouse_wip.rs#L116) · [`use_worker_material`:75](../../../src/db/postgres_production_map/worker_material_use.rs#L75) · [`capture_session_cycles_tx`:161](../../../src/db/postgres_qolip/mileage.rs#L161) · [`save_raw_material_assignment`:208](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L208) · [`generate_training_input_batches`:301](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L301) · [`set_apparatus_mode`:231](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L231) · [`put_queue_state_with_event`:376](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L376) · [`CYCLES`:13](../../../src/db/postgres_waste_bins/read.rs#L13) · [`daily_entries`:299](../../../src/db/postgres_waste_bins/read.rs#L299) · [`save_group`:193](../../../src/db/postgres_worker_group.rs#L193)
- **Bog‘liq kartalar** [BR-MACHINE-006](../rules/machine.md#br-machine-006) · [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-008](../rules/machine.md#br-machine-008) · [BR-MACHINE-011](../rules/machine.md#br-machine-011) · [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-QUEUE-005](../rules/queue.md#br-queue-005) · [BR-QUEUE-007](../rules/queue.md#br-queue-007) · [BR-QUEUE-008](../rules/queue.md#br-queue-008) · [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-004](../rules/run.md#br-run-004) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-RUN-008](../rules/run.md#br-run-008) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-PAUSE-008](../rules/pause.md#br-pause-008) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-006](../rules/close.md#br-close-006) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-010](../rules/map.md#br-map-010) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-REZKA-002](../rules/rezka.md#br-rezka-002) · [BR-REZKA-004](../rules/rezka.md#br-rezka-004) · [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-MATERIAL-011](../rules/material.md#br-material-011) · [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) · [BR-WASTE-001](../rules/waste.md#br-waste-001) · [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-TRAIN-001](../rules/train.md#br-train-001) · [BR-TRAIN-003](../rules/train.md#br-train-003) · [BR-TRAIN-004](../rules/train.md#br-train-004) · [BR-TRAIN-005](../rules/train.md#br-train-005)

## DB-003

`mini_apparatus_capacity_profiles` · TABLE

- **Yaratish** [`migrations/postgres/0034_apparatus_capacity_scheduling.sql:1`](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L1) `mini_apparatus_capacity_profiles` · [`PRIMARY KEY`:2](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L2) · [`CHECK`:14](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L14)
- **O‘zgarishlar va indekslar** [`0034`:66](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L66) · [`0055`:6](../../../migrations/postgres/0055_apparatus_capacity_identity.sql#L6) · [`0063`:29](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L29) · [`0064`:128](../../../migrations/postgres/0064_canonical_material_rule_apparatus_id.sql#L128) · [`0065`:253](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L253) · [`0066`:790](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L790) · [`0069`:197](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L197) · [`0070`:45](../../../migrations/postgres/0070_canonical_apparatus_clean_cutover.sql#L45)
- **INSERT** [`write_capacity`:160](../../../src/db/postgres_canonical_apparatus/projections.rs#L160)
- **Bog‘liq kartalar** [BR-QUEUE-006](../rules/queue.md#br-queue-006)

## DB-004

`mini_apparatus_collection_members` · TABLE

- **Yaratish** [`migrations/postgres/0075_apparatus_collections.sql:20`](../../../migrations/postgres/0075_apparatus_collections.sql#L20) `mini_apparatus_collection_members` · [`PRIMARY KEY`:24](../../../migrations/postgres/0075_apparatus_collections.sql#L24) · [`REFERENCES`:27](../../../migrations/postgres/0075_apparatus_collections.sql#L27) · [`CHECK`:33](../../../migrations/postgres/0075_apparatus_collections.sql#L33) · [`UNIQUE`:35](../../../migrations/postgres/0075_apparatus_collections.sql#L35)
- **O‘zgarishlar va indekslar** [`0075`:38](../../../migrations/postgres/0075_apparatus_collections.sql#L38)
- **DELETE** [`update`:133](../../../src/db/postgres_apparatus_collection.rs#L133)
- **Bog‘liq kartalar** [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## DB-005

`mini_apparatus_collections` · TABLE

- **Yaratish** [`migrations/postgres/0075_apparatus_collections.sql:1`](../../../migrations/postgres/0075_apparatus_collections.sql#L1) `mini_apparatus_collections` · [`PRIMARY KEY`:2](../../../migrations/postgres/0075_apparatus_collections.sql#L2) · [`CHECK`:7](../../../migrations/postgres/0075_apparatus_collections.sql#L7)
- **O‘zgarishlar va indekslar** [`0075`:17](../../../migrations/postgres/0075_apparatus_collections.sql#L17)
- **DELETE** [`delete`:168](../../../src/db/postgres_apparatus_collection.rs#L168)
- **UPDATE** [`update`:116](../../../src/db/postgres_apparatus_collection.rs#L116)
- **Bog‘liq kartalar** [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## DB-006

`mini_apparatus_downtimes` · TABLE

- **Yaratish** [`migrations/postgres/0034_apparatus_capacity_scheduling.sql:23`](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L23) `mini_apparatus_downtimes` · [`PRIMARY KEY`:24](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L24) · [`CHECK`:33](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L33)
- **O‘zgarishlar va indekslar** [`0034`:68](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L68) · [`0055`:14](../../../migrations/postgres/0055_apparatus_capacity_identity.sql#L14) · [`0063`:31](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L31) · [`0065`:256](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L256)
- **INSERT** [`put_apparatus_downtime`:51](../../../src/db/postgres_production_map/capacity/helpers.rs#L51)
- **SELECT** [`put_apparatus_schedule_reservation`:198](../../../src/db/postgres_production_map/capacity/helpers.rs#L198)
- **Bog‘liq kartalar** [BR-QUEUE-006](../rules/queue.md#br-queue-006) · [BR-QUEUE-007](../rules/queue.md#br-queue-007)

## DB-007

`mini_apparatus_material_rules` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:471`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L471) `mini_apparatus_material_rules` · [`PRIMARY KEY`:472](../../../migrations/postgres/0001_mini_erp_foundation.sql#L472) · [`CHECK`:478](../../../migrations/postgres/0001_mini_erp_foundation.sql#L478)
- **O‘zgarishlar va indekslar** [`0001`:483](../../../migrations/postgres/0001_mini_erp_foundation.sql#L483) · [`0062`:10](../../../migrations/postgres/0062_concurrency_idempotency_constraints.sql#L10) · [`0064`:7](../../../migrations/postgres/0064_canonical_material_rule_apparatus_id.sql#L7) · [`0065`:265](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L265) · [`0066`:788](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L788) · [`0069`:194](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L194) · [`0070`:82](../../../migrations/postgres/0070_canonical_apparatus_clean_cutover.sql#L82)
- **INSERT** [`write_material`:133](../../../src/db/postgres_canonical_apparatus/projections.rs#L133)
- **Bog‘liq kartalar** [BR-MATERIAL-009](../rules/material.md#br-material-009)

## DB-008

`mini_apparatus_order_transfers` · TABLE

- **Yaratish** [`migrations/postgres/0032_apparatus_order_transfers.sql:4`](../../../migrations/postgres/0032_apparatus_order_transfers.sql#L4) `mini_apparatus_order_transfers` · [`PRIMARY KEY`:5](../../../migrations/postgres/0032_apparatus_order_transfers.sql#L5) · [`UNIQUE`:6](../../../migrations/postgres/0032_apparatus_order_transfers.sql#L6) · [`CHECK`:20](../../../migrations/postgres/0032_apparatus_order_transfers.sql#L20)
- **O‘zgarishlar va indekslar** [`0032`:39](../../../migrations/postgres/0032_apparatus_order_transfers.sql#L39) · [`0063`:35](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L35) · [`0065`:262](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L262) · [`0068`:9](../../../migrations/postgres/0068_canonical_apparatus_fk_indexes.sql#L9) · [`0171`:3](../../../migrations/postgres/0171_requeued_apparatus_transfers.sql#L3)
- **DELETE** [`reset_all_orders`:209](../../../src/db/postgres_order_reset_parts/part_01.rs#L209)
- **INSERT** [`commit_apparatus_transfer`:130](../../../src/db/postgres_production_map/transfer/helpers.rs#L130)
- **SELECT** [`reset_all_orders`:394](../../../src/db/postgres_order_reset_parts/part_01.rs#L394) · [`load_apparatus_transfers_for_audit`:59](../../../src/db/postgres_production_map/transfer/helpers.rs#L59)
- **Bog‘liq kartalar** [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-HISTORY-004](../rules/history.md#br-history-004)

## DB-009

`mini_apparatus_queue_policies` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:274`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L274) `mini_apparatus_queue_policies` · [`PRIMARY KEY`:275](../../../migrations/postgres/0001_mini_erp_foundation.sql#L275) · [`CHECK`:282](../../../migrations/postgres/0001_mini_erp_foundation.sql#L282)
- **O‘zgarishlar va indekslar** [`0063`:17](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L17) · [`0064`:107](../../../migrations/postgres/0064_canonical_material_rule_apparatus_id.sql#L107) · [`0065`:241](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L241) · [`0066`:782](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L782) · [`0069`:191](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L191) · [`0070`:79](../../../migrations/postgres/0070_canonical_apparatus_clean_cutover.sql#L79)
- **INSERT** [`write_queue`:104](../../../src/db/postgres_canonical_apparatus/projections.rs#L104)
- **Bog‘liq kartalar** [BR-QUEUE-003](../rules/queue.md#br-queue-003)

## DB-010

`mini_apparatus_schedule_reservations` · TABLE

- **Yaratish** [`migrations/postgres/0034_apparatus_capacity_scheduling.sql:39`](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L39) `mini_apparatus_schedule_reservations` · [`PRIMARY KEY`:40](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L40) · [`UNIQUE`:41](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L41) · [`REFERENCES`:42](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L42) · [`CHECK`:56](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L56)
- **O‘zgarishlar va indekslar** [`0034`:71](../../../migrations/postgres/0034_apparatus_capacity_scheduling.sql#L71) · [`0035`:1](../../../migrations/postgres/0035_apparatus_schedule_paused_status.sql#L1) · [`0055`:22](../../../migrations/postgres/0055_apparatus_capacity_identity.sql#L22) · [`0063`:33](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L33) · [`0065`:259](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L259)
- **DELETE** [`reset_all_orders`:215](../../../src/db/postgres_order_reset_parts/part_01.rs#L215)
- **INSERT** [`put_apparatus_schedule_reservation`:212](../../../src/db/postgres_production_map/capacity/helpers.rs#L212)
- **SELECT** [`reset_all_orders`:396](../../../src/db/postgres_order_reset_parts/part_01.rs#L396) · [`reservations`:102](../../../src/db/postgres_production_map/capacity/helpers.rs#L102) · [`commit_apparatus_transfer`:106](../../../src/db/postgres_production_map/transfer/helpers.rs#L106)
- **UPDATE** [`restore`:303](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L303) · [`cancel_apparatus_schedule_reservation`:306](../../../src/db/postgres_production_map/capacity/helpers.rs#L306) · [`execute`:324](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L324) · [`commit_apparatus_transfer`:252](../../../src/db/postgres_production_map/transfer/helpers.rs#L252)
- **Bog‘liq kartalar** [BR-QUEUE-007](../rules/queue.md#br-queue-007) · [BR-QUEUE-008](../rules/queue.md#br-queue-008) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MAP-013](../rules/map.md#br-map-013)

## DB-011

`mini_auth_accounts` · TABLE

- **Yaratish** [`migrations/postgres/0126_auth_credentials.sql:2`](../../../migrations/postgres/0126_auth_credentials.sql#L2) `mini_auth_accounts` · [`PRIMARY KEY`:3](../../../migrations/postgres/0126_auth_credentials.sql#L3) · [`CHECK`:8](../../../migrations/postgres/0126_auth_credentials.sql#L8)
- **O‘zgarishlar va indekslar** [`0126`:24](../../../migrations/postgres/0126_auth_credentials.sql#L24)
- **INSERT** [`put_state`:302](../../../src/db/postgres_auth.rs#L302)
- **SELECT** [`state`:251](../../../src/db/postgres_auth.rs#L251) · [`access_code`:317](../../../src/db/postgres_auth.rs#L317) · [`states_for_refs`:376](../../../src/db/postgres_auth.rs#L376)
- **Bog‘liq kartalar** [BR-ACCESS-012](../rules/access.md#br-access-012) · [BR-ACCESS-013](../rules/access.md#br-access-013) · [BR-ACCESS-015](../rules/access.md#br-access-015)

## DB-012

`mini_auth_builtin_identities` · TABLE

- **Yaratish** [`migrations/postgres/0126_auth_credentials.sql:12`](../../../migrations/postgres/0126_auth_credentials.sql#L12) `mini_auth_builtin_identities` · [`PRIMARY KEY`:13](../../../migrations/postgres/0126_auth_credentials.sql#L13) · [`REFERENCES`:13](../../../migrations/postgres/0126_auth_credentials.sql#L13) · [`CHECK`:16](../../../migrations/postgres/0126_auth_credentials.sql#L16)
- **O‘zgarishlar va indekslar** [`0126`:25](../../../migrations/postgres/0126_auth_credentials.sql#L25)
- **SELECT** [`read_identity`:187](../../../src/db/postgres_auth.rs#L187)
- **Bog‘liq kartalar** [BR-ACCESS-013](../rules/access.md#br-access-013)

## DB-013

`mini_auth_code_vault` · TABLE

- **Yaratish** [`migrations/postgres/0129_admin_access_code_visibility.sql:3`](../../../migrations/postgres/0129_admin_access_code_visibility.sql#L3) `mini_auth_code_vault` · [`PRIMARY KEY`:4](../../../migrations/postgres/0129_admin_access_code_visibility.sql#L4) · [`REFERENCES`:4](../../../migrations/postgres/0129_admin_access_code_visibility.sql#L4) · [`CHECK`:6](../../../migrations/postgres/0129_admin_access_code_visibility.sql#L6)
- **O‘zgarishlar va indekslar** [`0129`:9](../../../migrations/postgres/0129_admin_access_code_visibility.sql#L9)
- **INSERT** [`save_code`:212](../../../src/db/postgres_auth.rs#L212)
- **SELECT** [`access_code`:317](../../../src/db/postgres_auth.rs#L317)
- **Bog‘liq kartalar** [BR-ACCESS-012](../rules/access.md#br-access-012) · [BR-ACCESS-015](../rules/access.md#br-access-015)
