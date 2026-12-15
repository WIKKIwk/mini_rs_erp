# SQL · DB-157 – DB-169

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-157

`mini_training_queue_events` · TABLE

- **Yaratish** [`migrations/postgres/0056_training_queue_events.sql:1`](../../../migrations/postgres/0056_training_queue_events.sql#L1) `mini_training_queue_events` · [`PRIMARY KEY`:2](../../../migrations/postgres/0056_training_queue_events.sql#L2)
- **O‘zgarishlar va indekslar** [`0056`:13](../../../migrations/postgres/0056_training_queue_events.sql#L13) · [`0065`:284](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L284) · [`0068`:28](../../../migrations/postgres/0068_canonical_apparatus_fk_indexes.sql#L28)
- **DELETE** [`delete_order`:48](../../../src/db/postgres_training_workspace_delete.rs#L48) · [`reset_queue_states`:120](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L120)
- **INSERT** [`put_queue_state_with_event`:389](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L389)
- **SELECT** [`completed_queue_events_for_actor`:71](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L71)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-TRAIN-005](../rules/train.md#br-train-005) · [BR-TRAIN-006](../rules/train.md#br-train-006) · [BR-TRAIN-007](../rules/train.md#br-train-007)

## DB-158

`mini_training_queue_states` · TABLE

- **Yaratish** [`migrations/postgres/0053_training_queue_states.sql:1`](../../../migrations/postgres/0053_training_queue_states.sql#L1) `mini_training_queue_states` · [`PRIMARY KEY`:6](../../../migrations/postgres/0053_training_queue_states.sql#L6)
- **O‘zgarishlar va indekslar** [`0053`:9](../../../migrations/postgres/0053_training_queue_states.sql#L9) · [`0063`:25](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L25) · [`0065`:249](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L249) · [`0066`:768](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L768)
- **DELETE** [`delete_order`:52](../../../src/db/postgres_training_workspace_delete.rs#L52) · [`reset_queue_states`:101](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L101)
- **INSERT** [`put_queue_state_with_event`:374](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L374)
- **SELECT** [`queue_state_records`:280](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L280)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-TRAIN-005](../rules/train.md#br-train-005) · [BR-TRAIN-006](../rules/train.md#br-train-006) · [BR-TRAIN-007](../rules/train.md#br-train-007)

## DB-159

`mini_training_quick_order_templates` · TABLE

- **Yaratish** [`migrations/postgres/0052_training_workspace.sql:15`](../../../migrations/postgres/0052_training_workspace.sql#L15) `mini_training_quick_order_templates` · [`PRIMARY KEY`:16](../../../migrations/postgres/0052_training_workspace.sql#L16)
- **O‘zgarishlar va indekslar** [`0052`:23](../../../migrations/postgres/0052_training_workspace.sql#L23)
- **DELETE** [`delete_order`:27](../../../src/db/postgres_training_workspace_delete.rs#L27)
- **SELECT** [`delete_order`:18](../../../src/db/postgres_training_workspace_delete.rs#L18)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## DB-160

`mini_training_raw_material_assignments` · TABLE

- **Yaratish** [`migrations/postgres/0052_training_workspace.sql:26`](../../../migrations/postgres/0052_training_workspace.sql#L26) `mini_training_raw_material_assignments` · [`PRIMARY KEY`:27](../../../migrations/postgres/0052_training_workspace.sql#L27)
- **O‘zgarishlar va indekslar** [`0052`:35](../../../migrations/postgres/0052_training_workspace.sql#L35) · [`0065`:286](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L286) · [`0068`:30](../../../migrations/postgres/0068_canonical_apparatus_fk_indexes.sql#L30)
- **DELETE** [`delete_order`:36](../../../src/db/postgres_training_workspace_delete.rs#L36) · [`delete_raw_material_assignment`:237](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L237)
- **INSERT** [`save_raw_material_assignment`:206](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L206)
- **SELECT** [`save_raw_material_assignment`:181](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L181)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-TRAIN-004](../rules/train.md#br-train-004)

## DB-161

`mini_training_returned_paint_reports` · TABLE

- **Yaratish** [`migrations/postgres/0054_training_returned_paint.sql:1`](../../../migrations/postgres/0054_training_returned_paint.sql#L1) `mini_training_returned_paint_reports` · [`PRIMARY KEY`:2](../../../migrations/postgres/0054_training_returned_paint.sql#L2)
- **O‘zgarishlar va indekslar** [`0054`:13](../../../migrations/postgres/0054_training_returned_paint.sql#L13) · [`0065`:302](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L302)
- **DELETE** [`delete_order`:32](../../../src/db/postgres_training_workspace_delete.rs#L32)
- **Bog‘liq kartalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## DB-162

`mini_warehouse_assignments` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:519`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L519) `mini_warehouse_assignments` · [`PRIMARY KEY`:526](../../../migrations/postgres/0001_mini_erp_foundation.sql#L526) · [`CHECK`:527](../../../migrations/postgres/0001_mini_erp_foundation.sql#L527)
- **O‘zgarishlar va indekslar** [`0003`:170](../../../migrations/postgres/0003_erp_data_integrity.sql#L170) · [`0066`:270](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L270)
- **DELETE** [`delete_child_warehouse`:178](../../../src/db/postgres_preparation/warehouses.rs#L178) · [`delete_warehouse_assignment`:80](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L80) · [`delete_warehouse`:192](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L192)
- **INSERT** [`create_child_warehouse`:24](../../../src/db/postgres_preparation/warehouses.rs#L24) · [`put_warehouse_assignment`:26](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L26)
- **SELECT** [`warehouse_lookup_query`:27](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L27) · [`enqueue_transfer_chat_events_tx`:86](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L86) · [`legacy_rezka_layout`:34](../../../src/db/postgres_preparation/guided_rezka.rs#L34) · [`material_warehouse_options`:29](../../../src/db/postgres_preparation/materials.rs#L29) · [`update_inventory_roll_notes`:158](../../../src/db/postgres_preparation/output_notes.rs#L158) · [`receive_raw_material_paddon`:243](../../../src/db/postgres_preparation/paddons.rs#L243) · [`track_paddon_print`:36](../../../src/db/postgres_preparation/paddons/printing.rs#L36) · [`snapshot_inner`:36](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L36) · [`split`:346](../../../src/db/postgres_raw_material_split.rs#L346) · [`assigned_warehouse`:26](../../../src/db/postgres_waste_bins/warehouse.rs#L26)
- **UPDATE** [`rename_child_warehouse`:76](../../../src/db/postgres_preparation/warehouses.rs#L76)
- **Bog‘liq kartalar** [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-SPLIT-002](../rules/split.md#br-split-002) · [BR-SPLIT-003](../rules/split.md#br-split-003) · [BR-SPLIT-004](../rules/split.md#br-split-004) · [BR-SPLIT-005](../rules/split.md#br-split-005) · [BR-PADDON-012](../rules/paddon.md#br-paddon-012) · [BR-PADDON-015](../rules/paddon.md#br-paddon-015) · [BR-WASTE-008](../rules/waste.md#br-waste-008) · [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-010](../rules/stock.md#br-stock-010) · [BR-STOCK-011](../rules/stock.md#br-stock-011)

## DB-163

`mini_warehouses` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:507`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L507) `mini_warehouses` · [`PRIMARY KEY`:508](../../../migrations/postgres/0001_mini_erp_foundation.sql#L508) · [`CHECK`:515](../../../migrations/postgres/0001_mini_erp_foundation.sql#L515) · [`UNIQUE`:516](../../../migrations/postgres/0001_mini_erp_foundation.sql#L516)
- **O‘zgarishlar va indekslar** [`0001`:1177](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1177) · [`0029`:94](../../../migrations/postgres/0029_inventory_movements.sql#L94) · [`0127`:2](../../../migrations/postgres/0127_preparation_warehouse_management.sql#L2) · [`0165`:110](../../../migrations/postgres/0165_qolip_reworks.sql#L110) · [`0174`:138](../../../migrations/postgres/0174_qolip_storage_guards.sql#L138) · [`0210`:1](../../../migrations/postgres/0210_waste_warehouses.sql#L1) · [`0221`:47](../../../migrations/postgres/0221_material_warehouse_versions.sql#L47)
- **DELETE** [`delete_child_warehouse`:181](../../../src/db/postgres_preparation/warehouses.rs#L181) · [`delete_warehouse`:200](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L200)
- **INSERT** [`create_child_warehouse`:17](../../../src/db/postgres_preparation/warehouses.rs#L17) · [`put_warehouse`:71](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L71)
- **SELECT** [`soft_delete_stock_entry`:185](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L185) · [`inventory_asset_projection`:66](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L66) · [`warehouse_lookup_query`:31](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L31) · [`material_warehouse_options`:22](../../../src/db/postgres_preparation/materials.rs#L22) · [`update_inventory_roll_notes`:153](../../../src/db/postgres_preparation/output_notes.rs#L153) · [`receive_raw_material_paddon`:247](../../../src/db/postgres_preparation/paddons.rs#L247) · [`issue_raw_material_paddon`:143](../../../src/db/postgres_preparation/paddons/issues.rs#L143) · [`track_paddon_print`:35](../../../src/db/postgres_preparation/paddons/printing.rs#L35) · [`accept_received_transfer`:37](../../../src/db/postgres_preparation/transfer_receipts.rs#L37) · [`delete_child_warehouse`:138](../../../src/db/postgres_preparation/warehouses.rs#L138) · [`reverse_receipt`:300](../../../src/db/postgres_preparation_parts/create_material.rs#L300) · [`snapshot_inner`:29](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L29) · [`PACKED_ROLL`:26](../../../src/db/postgres_raw_material_split.rs#L26) · [`split`:345](../../../src/db/postgres_raw_material_split.rs#L345) · [`warehouse_stock_rolls`:429](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L429) · [`delete_warehouse`:129](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L129) · [`assigned_warehouse`:25](../../../src/db/postgres_waste_bins/warehouse.rs#L25)
- **UPDATE** [`rename_child_warehouse`:63](../../../src/db/postgres_preparation/warehouses.rs#L63)
- **Bog‘liq kartalar** [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-SPLIT-001](../rules/split.md#br-split-001) · [BR-SPLIT-002](../rules/split.md#br-split-002) · [BR-SPLIT-003](../rules/split.md#br-split-003) · [BR-SPLIT-004](../rules/split.md#br-split-004) · [BR-SPLIT-005](../rules/split.md#br-split-005) · [BR-PADDON-012](../rules/paddon.md#br-paddon-012) · [BR-PADDON-014](../rules/paddon.md#br-paddon-014) · [BR-PADDON-015](../rules/paddon.md#br-paddon-015) · [BR-WASTE-008](../rules/waste.md#br-waste-008) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-009](../rules/stock.md#br-stock-009) · [BR-STOCK-010](../rules/stock.md#br-stock-010) · [BR-STOCK-014](../rules/stock.md#br-stock-014)

## DB-164

`mini_waste_bin_apparatuses` · TABLE

- **Yaratish** [`migrations/postgres/0211_waste_bin_access.sql:12`](../../../migrations/postgres/0211_waste_bin_access.sql#L12) `mini_waste_bin_apparatuses` · [`REFERENCES`:13](../../../migrations/postgres/0211_waste_bin_access.sql#L13) · [`PRIMARY KEY`:15](../../../migrations/postgres/0211_waste_bin_access.sql#L15)
- **O‘zgarishlar va indekslar** [`0211`:27](../../../migrations/postgres/0211_waste_bin_access.sql#L27)
- **DELETE** [`write`:48](../../../src/db/postgres_waste_bins/access.rs#L48)
- **INSERT** [`write`:53](../../../src/db/postgres_waste_bins/access.rs#L53)
- **SELECT** [`BINS`:7](../../../src/db/postgres_waste_bins/read.rs#L7)
- **Bog‘liq kartalar** [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-003](../rules/waste.md#br-waste-003)

## DB-165

`mini_waste_bin_cycles` · TABLE

- **Yaratish** [`migrations/postgres/0208_waste_bins.sql:9`](../../../migrations/postgres/0208_waste_bins.sql#L9) `mini_waste_bin_cycles` · [`PRIMARY KEY`:10](../../../migrations/postgres/0208_waste_bins.sql#L10) · [`REFERENCES`:11](../../../migrations/postgres/0208_waste_bins.sql#L11) · [`CHECK`:12](../../../migrations/postgres/0208_waste_bins.sql#L12)
- **O‘zgarishlar va indekslar** [`0208`:30](../../../migrations/postgres/0208_waste_bins.sql#L30) · [`0211`:9](../../../migrations/postgres/0211_waste_bin_access.sql#L9)
- **INSERT** [`create_cycle`:215](../../../src/db/postgres_waste_bins.rs#L215)
- **SELECT** [`CYCLES`:34](../../../src/db/postgres_waste_bins/read.rs#L34)
- **UPDATE** [`submit`:485](../../../src/db/postgres_waste_bins.rs#L485) · [`reset`:637](../../../src/db/postgres_waste_bins.rs#L637)
- **Bog‘liq kartalar** [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-004](../rules/waste.md#br-waste-004) · [BR-WASTE-007](../rules/waste.md#br-waste-007) · [BR-WASTE-009](../rules/waste.md#br-waste-009)

## DB-166

`mini_waste_bin_entries` · TABLE

- **Yaratish** [`migrations/postgres/0208_waste_bins.sql:36`](../../../migrations/postgres/0208_waste_bins.sql#L36) `mini_waste_bin_entries` · [`PRIMARY KEY`:37](../../../migrations/postgres/0208_waste_bins.sql#L37) · [`CHECK`:38](../../../migrations/postgres/0208_waste_bins.sql#L38) · [`REFERENCES`:42](../../../migrations/postgres/0208_waste_bins.sql#L42) · [`UNIQUE`:57](../../../migrations/postgres/0208_waste_bins.sql#L57)
- **O‘zgarishlar va indekslar** [`0208`:60](../../../migrations/postgres/0208_waste_bins.sql#L60)
- **INSERT** [`record_production_waste`:92](../../../src/db/postgres_waste_bins/entries.rs#L92)
- **SELECT** [`previously_recorded`:52](../../../src/db/postgres_waste_bins/entries.rs#L52) · [`reconcile`:211](../../../src/db/postgres_waste_bins/entries.rs#L211) · [`CYCLES`:17](../../../src/db/postgres_waste_bins/read.rs#L17) · [`daily_entries`:298](../../../src/db/postgres_waste_bins/read.rs#L298)
- **UPDATE** [`record_production_waste`:128](../../../src/db/postgres_waste_bins/entries.rs#L128) · [`reconcile`:239](../../../src/db/postgres_waste_bins/entries.rs#L239)
- **Bog‘liq kartalar** [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-WASTE-001](../rules/waste.md#br-waste-001) · [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-005](../rules/waste.md#br-waste-005) · [BR-WASTE-006](../rules/waste.md#br-waste-006)

## DB-167

`mini_waste_bin_manual_coverage` · TABLE

- **Yaratish** [`migrations/postgres/0208_waste_bins.sql:66`](../../../migrations/postgres/0208_waste_bins.sql#L66) `mini_waste_bin_manual_coverage` · [`REFERENCES`:67](../../../migrations/postgres/0208_waste_bins.sql#L67) · [`CHECK`:69](../../../migrations/postgres/0208_waste_bins.sql#L69) · [`PRIMARY KEY`:70](../../../migrations/postgres/0208_waste_bins.sql#L70)
- **O‘zgarishlar va indekslar** [`0208`:72](../../../migrations/postgres/0208_waste_bins.sql#L72)
- **INSERT** [`cover_manual`:166](../../../src/db/postgres_waste_bins/entries.rs#L166)
- **SELECT** [`cover_manual`:149](../../../src/db/postgres_waste_bins/entries.rs#L149)
- **Bog‘liq kartalar** [BR-WASTE-005](../rules/waste.md#br-waste-005)

## DB-168

`mini_waste_bin_receipts` · TABLE

- **Yaratish** [`migrations/postgres/0208_waste_bins.sql:74`](../../../migrations/postgres/0208_waste_bins.sql#L74) `mini_waste_bin_receipts` · [`PRIMARY KEY`:75](../../../migrations/postgres/0208_waste_bins.sql#L75) · [`REFERENCES`:75](../../../migrations/postgres/0208_waste_bins.sql#L75) · [`CHECK`:78](../../../migrations/postgres/0208_waste_bins.sql#L78)
- **O‘zgarishlar va indekslar** [`0208`:93](../../../migrations/postgres/0208_waste_bins.sql#L93)
- **INSERT** [`receive_with_expected`:596](../../../src/db/postgres_waste_bins.rs#L596)
- **SELECT** [`CYCLES`:35](../../../src/db/postgres_waste_bins/read.rs#L35)
- **Bog‘liq kartalar** [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-008](../rules/waste.md#br-waste-008)

## DB-169

`mini_waste_bins` · TABLE

- **Yaratish** [`migrations/postgres/0208_waste_bins.sql:1`](../../../migrations/postgres/0208_waste_bins.sql#L1) `mini_waste_bins` · [`PRIMARY KEY`:2](../../../migrations/postgres/0208_waste_bins.sql#L2) · [`CHECK`:2](../../../migrations/postgres/0208_waste_bins.sql#L2)
- **O‘zgarishlar va indekslar** [`0208`:89](../../../migrations/postgres/0208_waste_bins.sql#L89) · [`0211`:1](../../../migrations/postgres/0211_waste_bin_access.sql#L1) · [`0213`:9](../../../migrations/postgres/0213_waste_bin_generated_codes.sql#L9)
- **INSERT** [`register`:309](../../../src/db/postgres_waste_bins.rs#L309)
- **SELECT** [`register`:284](../../../src/db/postgres_waste_bins.rs#L284) · [`BINS`:9](../../../src/db/postgres_waste_bins/read.rs#L9)
- **UPDATE** [`configure`:362](../../../src/db/postgres_waste_bins.rs#L362)
- **Bog‘liq kartalar** [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-003](../rules/waste.md#br-waste-003)
