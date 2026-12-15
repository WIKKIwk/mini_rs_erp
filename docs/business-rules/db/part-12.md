# SQL · DB-144 – DB-156

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-144

`mini_rezka_astatka_operations` · TABLE

- **Yaratish** [`migrations/postgres/0149_rezka_astatka_idempotency.sql:3`](../../../migrations/postgres/0149_rezka_astatka_idempotency.sql#L3) `mini_rezka_astatka_operations` · [`CHECK`:5](../../../migrations/postgres/0149_rezka_astatka_idempotency.sql#L5) · [`PRIMARY KEY`:14](../../../migrations/postgres/0149_rezka_astatka_idempotency.sql#L14)
- **O‘zgarishlar va indekslar** [`0149`:16](../../../migrations/postgres/0149_rezka_astatka_idempotency.sql#L16)
- **INSERT** [`commit_rezka_report`:313](../../../src/db/postgres_production_map/stage_execution.rs#L313)
- **SELECT** [`commit_rezka_report`:290](../../../src/db/postgres_production_map/stage_execution.rs#L290)
- **Bog‘liq kartalar** [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-REZKA-006](../rules/rezka.md#br-rezka-006)

## DB-145

`mini_rezka_astatka_reports` · TABLE

- **Yaratish** [`migrations/postgres/0041_rezka_astatka_reports.sql:1`](../../../migrations/postgres/0041_rezka_astatka_reports.sql#L1) `mini_rezka_astatka_reports` · [`PRIMARY KEY`:2](../../../migrations/postgres/0041_rezka_astatka_reports.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0041_rezka_astatka_reports.sql#L3) · [`CHECK`:18](../../../migrations/postgres/0041_rezka_astatka_reports.sql#L18)
- **O‘zgarishlar va indekslar** [`0041`:33](../../../migrations/postgres/0041_rezka_astatka_reports.sql#L33) · [`0046`:16](../../../migrations/postgres/0046_production_progress_bobina.sql#L16) · [`0051`:118](../../../migrations/postgres/0051_quantity_precision.sql#L118) · [`0065`:296](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L296) · [`0068`:38](../../../migrations/postgres/0068_canonical_apparatus_fk_indexes.sql#L38) · [`0146`:48](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L48)
- **DELETE** [`reset_all_orders`:233](../../../src/db/postgres_order_reset_parts/part_01.rs#L233)
- **INSERT** [`put_rezka_astatka_report_tx`:252](../../../src/db/postgres_production_map/astatka/helpers.rs#L252)
- **SELECT** [`create_reset_targets`:75](../../../src/db/postgres_order_reset_parts/part_02.rs#L75)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-REZKA-005](../rules/rezka.md#br-rezka-005)

## DB-146

`mini_rps_batch_history` · TABLE

- **Yaratish** [`migrations/postgres/0021_rps_batch_history.sql:3`](../../../migrations/postgres/0021_rps_batch_history.sql#L3) `mini_rps_batch_history` · [`PRIMARY KEY`:12](../../../migrations/postgres/0021_rps_batch_history.sql#L12) · [`CHECK`:13](../../../migrations/postgres/0021_rps_batch_history.sql#L13)
- **O‘zgarishlar va indekslar** [`0021`:21](../../../migrations/postgres/0021_rps_batch_history.sql#L21)
- **INSERT** [`complete`:67](../../../src/db/postgres_rps_batch.rs#L67)
- **SELECT** [`update_output_notes`:55](../../../src/db/postgres_preparation/output_notes.rs#L55) · [`mini_rps_batch_history`:6](../../../src/db/postgres_preparation/production_journal.sql#L6)
- **Bog‘liq kartalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-SYNC-009](../rules/sync.md#br-sync-009) · [BR-BATCH-006](../rules/batch.md#br-batch-006)

## DB-147

`mini_rps_batch_identities` · TABLE

- **Yaratish** [`migrations/postgres/0022_rps_batch_codes.sql:3`](../../../migrations/postgres/0022_rps_batch_codes.sql#L3) `mini_rps_batch_identities` · [`PRIMARY KEY`:4](../../../migrations/postgres/0022_rps_batch_codes.sql#L4) · [`UNIQUE`:8](../../../migrations/postgres/0022_rps_batch_codes.sql#L8) · [`CHECK`:10](../../../migrations/postgres/0022_rps_batch_codes.sql#L10)
- **INSERT** [`reserve_batch_identity`:260](../../../src/db/postgres_rps_batch.rs#L260)
- **SELECT** [`reserve_batch_identity`:273](../../../src/db/postgres_rps_batch.rs#L273)
- **Bog‘liq kartalar** [BR-BATCH-002](../rules/batch.md#br-batch-002)

## DB-148

`mini_rps_batches` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:950`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L950) `mini_rps_batches` · [`PRIMARY KEY`:951](../../../migrations/postgres/0001_mini_erp_foundation.sql#L951) · [`CHECK`:960](../../../migrations/postgres/0001_mini_erp_foundation.sql#L960)
- **O‘zgarishlar va indekslar** [`0001`:1217](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1217)
- **INSERT** [`upsert_current_batch`:219](../../../src/db/postgres_rps_batch.rs#L219)
- **SELECT** [`delete_owned_material`:332](../../../src/db/postgres_preparation/materials.rs#L332) · [`update_output_notes`:52](../../../src/db/postgres_preparation/output_notes.rs#L52) · [`mini_rps_batches`:3](../../../src/db/postgres_preparation/production_journal.sql#L3) · [`delete_child_warehouse`:169](../../../src/db/postgres_preparation/warehouses.rs#L169)
- **UPDATE** [`update_operational_item_projections`:358](../../../src/db/postgres_admin_catalog/helpers.rs#L358)
- **Bog‘liq kartalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-SYNC-009](../rules/sync.md#br-sync-009) · [BR-BATCH-002](../rules/batch.md#br-batch-002) · [BR-BATCH-003](../rules/batch.md#br-batch-003) · [BR-BATCH-004](../rules/batch.md#br-batch-004) · [BR-BATCH-005](../rules/batch.md#br-batch-005) · [BR-BATCH-006](../rules/batch.md#br-batch-006) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## DB-149

`mini_scanned_wip_inputs` · TABLE

- **Yaratish** [`migrations/postgres/0184_scanned_wip_inputs.sql:3`](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) `mini_scanned_wip_inputs` · [`PRIMARY KEY`:4](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L4) · [`CHECK`:10](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L10) · [`UNIQUE`:23](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L23)
- **O‘zgarishlar va indekslar** [`0184`:25](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L25)
- **INSERT** [`after_claim_tx`:132](../../../src/db/postgres_production_map/scanned_wip.rs#L132) · [`execute`:149](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L149)
- **SELECT** [`history_tx`:166](../../../src/db/postgres_production_map/scanned_wip.rs#L166) · [`execute`:34](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L34)
- **Bog‘liq kartalar** [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006)

## DB-150

`mini_stage_order_controls` · TABLE

- **Yaratish** [`migrations/postgres/0162_stage_order_controls.sql:17`](../../../migrations/postgres/0162_stage_order_controls.sql#L17) `mini_stage_order_controls` · [`REFERENCES`:18](../../../migrations/postgres/0162_stage_order_controls.sql#L18) · [`CHECK`:20](../../../migrations/postgres/0162_stage_order_controls.sql#L20) · [`PRIMARY KEY`:23](../../../migrations/postgres/0162_stage_order_controls.sql#L23)
- **O‘zgarishlar va indekslar** [`0162`:42](../../../migrations/postgres/0162_stage_order_controls.sql#L42)
- **INSERT** [`save_stage_control_tx`:199](../../../src/db/postgres_production_map/order_control/helpers.rs#L199)
- **SELECT** [`order_list_catalog_tx`:173](../../../src/db/postgres_preparation/orders.rs#L173) · [`execute`:235](../../../src/db/postgres_production_map/cancel_start.rs#L235) · [`refresh_production_order_lifecycle_tx`:369](../../../src/db/postgres_production_map/lifecycle.rs#L369) · [`save_stage_control_tx`:190](../../../src/db/postgres_production_map/order_control/helpers.rs#L190) · [`blocks_return`:213](../../../src/db/postgres_production_map/qolip/returns.rs#L213) · [`history_tx`:238](../../../src/db/postgres_production_map/scanned_wip.rs#L238)
- **Bog‘liq kartalar** [BR-RUN-004](../rules/run.md#br-run-004) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## DB-151

`mini_system_users` · TABLE

- **Yaratish** [`migrations/postgres/0004_system_users.sql:1`](../../../migrations/postgres/0004_system_users.sql#L1) `mini_system_users` · [`PRIMARY KEY`:2](../../../migrations/postgres/0004_system_users.sql#L2) · [`CHECK`:10](../../../migrations/postgres/0004_system_users.sql#L10)
- **O‘zgarishlar va indekslar** [`0004`:17](../../../migrations/postgres/0004_system_users.sql#L17) · [`0006`:1](../../../migrations/postgres/0006_boyoqchi_returned_paint.sql#L1) · [`0093`:4](../../../migrations/postgres/0093_preparation_master.sql#L4) · [`0097`:4](../../../migrations/postgres/0097_raw_material_split.sql#L4) · [`0172`:1](../../../migrations/postgres/0172_sales_manager.sql#L1) · [`0178`:1](../../../migrations/postgres/0178_brigader.sql#L1) · [`0192`:1](../../../migrations/postgres/0192_rezka_master.sql#L1) · [`0196`:1](../../../migrations/postgres/0196_metalayzer_role.sql#L1) · [`0209`:1](../../../migrations/postgres/0209_waste_receiver_role.sql#L1)
- **INSERT** [`upsert_user`:73](../../../src/db/postgres_system_user.rs#L73)
- **SELECT** [`assign_responsibility`:23](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L23)
- **Bog‘liq kartalar** [BR-ACCESS-009](../rules/access.md#br-access-009) · [BR-PREP-001](../rules/prep.md#br-prep-001)

## DB-152

`mini_training_apparatus_modes` · TABLE

- **Yaratish** [`migrations/postgres/0052_training_workspace.sql:42`](../../../migrations/postgres/0052_training_workspace.sql#L42) `mini_training_apparatus_modes` · [`PRIMARY KEY`:43](../../../migrations/postgres/0052_training_workspace.sql#L43)
- **O‘zgarishlar va indekslar** [`0065`:288](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L288) · [`0066`:786](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L786)
- **INSERT** [`set_apparatus_mode`:229](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L229)
- **Bog‘liq kartalar** [BR-TRAIN-001](../rules/train.md#br-train-001)

## DB-153

`mini_training_input_batches` · TABLE

- **Yaratish** [`migrations/postgres/0057_training_input_batches.sql:1`](../../../migrations/postgres/0057_training_input_batches.sql#L1) `mini_training_input_batches` · [`PRIMARY KEY`:2](../../../migrations/postgres/0057_training_input_batches.sql#L2)
- **O‘zgarishlar va indekslar** [`0057`:10](../../../migrations/postgres/0057_training_input_batches.sql#L10) · [`0059`:1](../../../migrations/postgres/0059_training_input_batch_sets.sql#L1) · [`0065`:290](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L290) · [`0068`:32](../../../migrations/postgres/0068_canonical_apparatus_fk_indexes.sql#L32)
- **DELETE** [`delete_order`:40](../../../src/db/postgres_training_workspace_delete.rs#L40) · [`delete_training_input_batch`:27](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L27)
- **INSERT** [`generate_training_input_batches`:299](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L299)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-TRAIN-003](../rules/train.md#br-train-003)

## DB-154

`mini_training_order_images` · TABLE

- **Yaratish** [`migrations/postgres/0052_training_workspace.sql:48`](../../../migrations/postgres/0052_training_workspace.sql#L48) `mini_training_order_images` · [`PRIMARY KEY`:56](../../../migrations/postgres/0052_training_workspace.sql#L56)
- **DELETE** [`delete_order`:22](../../../src/db/postgres_training_workspace_delete.rs#L22) · [`delete_image`:292](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L292)
- **INSERT** [`save_image`:239](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L239)
- **SELECT** [`image`:268](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L268)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-TRAIN-008](../rules/train.md#br-train-008)

## DB-155

`mini_training_production_maps` · TABLE

- **Yaratish** [`migrations/postgres/0052_training_workspace.sql:5`](../../../migrations/postgres/0052_training_workspace.sql#L5) `mini_training_production_maps` · [`PRIMARY KEY`:6](../../../migrations/postgres/0052_training_workspace.sql#L6)
- **O‘zgarishlar va indekslar** [`0052`:12](../../../migrations/postgres/0052_training_workspace.sql#L12)
- **DELETE** [`delete_order`:56](../../../src/db/postgres_training_workspace_delete.rs#L56)
- **SELECT** [`prepare_map_for_save`:121](../../../src/db/postgres_training_workspace_parts/part_01.rs#L121)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## DB-156

`mini_training_progress_batches` · TABLE

- **Yaratish** [`migrations/postgres/0058_training_progress_batches.sql:1`](../../../migrations/postgres/0058_training_progress_batches.sql#L1) `mini_training_progress_batches` · [`PRIMARY KEY`:2](../../../migrations/postgres/0058_training_progress_batches.sql#L2) · [`UNIQUE`:5](../../../migrations/postgres/0058_training_progress_batches.sql#L5)
- **O‘zgarishlar va indekslar** [`0058`:10](../../../migrations/postgres/0058_training_progress_batches.sql#L10) · [`0063`:27](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L27) · [`0065`:251](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L251)
- **DELETE** [`delete_order`:44](../../../src/db/postgres_training_workspace_delete.rs#L44) · [`delete_training_input_batch`:45](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L45)
- **INSERT** [`put_training_progress_batches`:134](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L134) · [`put_queue_state_with_event`:410](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L410)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-TRAIN-003](../rules/train.md#br-train-003) · [BR-TRAIN-005](../rules/train.md#br-train-005)
