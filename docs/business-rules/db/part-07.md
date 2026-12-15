# SQL · DB-079 – DB-091

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-079

`mini_preparation_operations` · TABLE

- **Yaratish** [`migrations/postgres/0093_preparation_master.sql:23`](../../../migrations/postgres/0093_preparation_master.sql#L23) `mini_preparation_operations` · [`PRIMARY KEY`:24](../../../migrations/postgres/0093_preparation_master.sql#L24) · [`REFERENCES`:25](../../../migrations/postgres/0093_preparation_master.sql#L25) · [`CHECK`:26](../../../migrations/postgres/0093_preparation_master.sql#L26) · [`UNIQUE`:32](../../../migrations/postgres/0093_preparation_master.sql#L32)
- **O‘zgarishlar va indekslar** [`0093`:35](../../../migrations/postgres/0093_preparation_master.sql#L35) · [`0119`:4](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L4) · [`0127`:45](../../../migrations/postgres/0127_preparation_warehouse_management.sql#L45)
- **INSERT** [`record`:258](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258)
- **SELECT** [`delete_owned_material`:344](../../../src/db/postgres_preparation/materials.rs#L344) · [`accept_received_transfer`:84](../../../src/db/postgres_preparation/transfer_receipts.rs#L84) · [`consume`:37](../../../src/db/postgres_preparation_parts/consume.rs#L37) · [`replay`:320](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L320) · [`snapshot_inner`:296](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L296)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-011](../rules/prep.md#br-prep-011) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PREP-014](../rules/prep.md#br-prep-014) · [BR-PREP-015](../rules/prep.md#br-prep-015) · [BR-PREP-016](../rules/prep.md#br-prep-016)

## DB-080

`mini_preparation_order_formula_exclusions` · TABLE

- **Yaratish** [`migrations/postgres/0181_preparation_order_formula_exclusions.sql:1`](../../../migrations/postgres/0181_preparation_order_formula_exclusions.sql#L1) `mini_preparation_order_formula_exclusions` · [`REFERENCES`:3](../../../migrations/postgres/0181_preparation_order_formula_exclusions.sql#L3) · [`PRIMARY KEY`:8](../../../migrations/postgres/0181_preparation_order_formula_exclusions.sql#L8)
- **O‘zgarishlar va indekslar** [`0181`:13](../../../migrations/postgres/0181_preparation_order_formula_exclusions.sql#L13) · [`0190`:20](../../../migrations/postgres/0190_preparation_shared_order_recipes.sql#L20)
- **DELETE** [`restore`:53](../../../src/db/postgres_preparation/formula_variant_orders.rs#L53)
- **INSERT** [`remove_formula_variant_from_order`:276](../../../src/db/postgres_preparation/formula_variant_orders.rs#L276)
- **SELECT** [`formula_catalog_rows`:95](../../../src/db/postgres_preparation/formula_catalog.rs#L95) · [`rename_formula_variant`:192](../../../src/db/postgres_preparation/formula_variant_orders.rs#L192) · [`require_visible_variant`:356](../../../src/db/postgres_preparation/formula_variant_orders.rs#L356) · [`reuse_formula_variant_in_order`:102](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L102)
- **Bog‘liq kartalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-003](../rules/formula.md#br-formula-003) · [BR-FORMULA-004](../rules/formula.md#br-formula-004) · [BR-FORMULA-006](../rules/formula.md#br-formula-006)

## DB-081

`mini_preparation_order_formula_selections` · TABLE

- **Yaratish** [`migrations/postgres/0188_preparation_formula_revisions.sql:21`](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L21) `mini_preparation_order_formula_selections` · [`CHECK`:28](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L28) · [`PRIMARY KEY`:29](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L29) · [`REFERENCES`:31](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L31)
- **O‘zgarishlar va indekslar** [`0188`:35](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L35) · [`0189`:5](../../../migrations/postgres/0189_preparation_empty_recipe_drafts.sql#L5) · [`0190`:13](../../../migrations/postgres/0190_preparation_shared_order_recipes.sql#L13) · [`0214`:12](../../../migrations/postgres/0214_preparation_formula_live.sql#L12)
- **INSERT** [`pin_order_recipe`:195](../../../src/db/postgres_preparation/formula_revisions.rs#L195)
- **SELECT** [`formula_catalog_rows`:29](../../../src/db/postgres_preparation/formula_catalog.rs#L29) · [`rename_formula_variant`:185](../../../src/db/postgres_preparation/formula_variant_orders.rs#L185) · [`reuse_formula_variant_in_order`:97](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L97)
- **UPDATE** [`rename_formula_variant`:236](../../../src/db/postgres_preparation/formula_variant_orders.rs#L236)
- **Bog‘liq kartalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-003](../rules/formula.md#br-formula-003) · [BR-FORMULA-004](../rules/formula.md#br-formula-004) · [BR-FORMULA-006](../rules/formula.md#br-formula-006)

## DB-082

`mini_preparation_output_notes` · TABLE

- **Yaratish** [`migrations/postgres/0199_preparation_output_notes.sql:1`](../../../migrations/postgres/0199_preparation_output_notes.sql#L1) `mini_preparation_output_notes` · [`CHECK`:2](../../../migrations/postgres/0199_preparation_output_notes.sql#L2) · [`PRIMARY KEY`:9](../../../migrations/postgres/0199_preparation_output_notes.sql#L9)
- **O‘zgarishlar va indekslar** [`0203`:1](../../../migrations/postgres/0203_preparation_output_note_audience.sql#L1)
- **INSERT** [`update_output_notes`:103](../../../src/db/postgres_preparation/output_notes.rs#L103)
- **SELECT** [`update_output_notes`:77](../../../src/db/postgres_preparation/output_notes.rs#L77) · [`output_notes_for_inventory_groups`:262](../../../src/db/postgres_preparation/output_notes.rs#L262)
- **Bog‘liq kartalar** [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-HISTORY-008](../rules/history.md#br-history-008)

## DB-083

`mini_preparation_production_order_notes` · TABLE

- **Yaratish** [`migrations/postgres/0198_preparation_production_order_notes.sql:6`](../../../migrations/postgres/0198_preparation_production_order_notes.sql#L6) `mini_preparation_production_order_notes` · [`PRIMARY KEY`:7](../../../migrations/postgres/0198_preparation_production_order_notes.sql#L7) · [`CHECK`:7](../../../migrations/postgres/0198_preparation_production_order_notes.sql#L7)
- **DELETE** [`reset_all_orders`:186](../../../src/db/postgres_order_reset_parts/part_01.rs#L186)
- **INSERT** [`update_production_order_note`:47](../../../src/db/postgres_preparation/production_notes.rs#L47)
- **SELECT** [`reset_all_orders`:388](../../../src/db/postgres_order_reset_parts/part_01.rs#L388) · [`production_journal_order`:138](../../../src/db/postgres_preparation/production_journal.rs#L138) · [`update_production_order_note`:36](../../../src/db/postgres_preparation/production_notes.rs#L36)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-007](../rules/history.md#br-history-007)

## DB-084

`mini_preparation_receipt_reversals` · TABLE

- **Yaratish** [`migrations/postgres/0119_preparation_receipt_reversals.sql:14`](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L14) `mini_preparation_receipt_reversals` · [`PRIMARY KEY`:15](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L15) · [`REFERENCES`:16](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L16) · [`UNIQUE`:17](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L17) · [`CHECK`:24](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L24)
- **O‘zgarishlar va indekslar** [`0119`:30](../../../migrations/postgres/0119_preparation_receipt_reversals.sql#L30)
- **INSERT** [`reverse_receipt`:447](../../../src/db/postgres_preparation_parts/create_material.rs#L447)
- **SELECT** [`reverse_receipt`:318](../../../src/db/postgres_preparation_parts/create_material.rs#L318)
- **Bog‘liq kartalar** [BR-PREP-013](../rules/prep.md#br-prep-013)

## DB-085

`mini_preparation_receipts` · TABLE

- **Yaratish** [`migrations/postgres/0093_preparation_master.sql:39`](../../../migrations/postgres/0093_preparation_master.sql#L39) `mini_preparation_receipts` · [`PRIMARY KEY`:40](../../../migrations/postgres/0093_preparation_master.sql#L40) · [`REFERENCES`:40](../../../migrations/postgres/0093_preparation_master.sql#L40) · [`UNIQUE`:41](../../../migrations/postgres/0093_preparation_master.sql#L41) · [`CHECK`:44](../../../migrations/postgres/0093_preparation_master.sql#L44)
- **O‘zgarishlar va indekslar** [`0093`:47](../../../migrations/postgres/0093_preparation_master.sql#L47) · [`0113`:7](../../../migrations/postgres/0113_preparation_receipts_catalog_items.sql#L7)
- **INSERT** [`receive_paddon_unit`:503](../../../src/db/postgres_preparation/paddons.rs#L503) · [`received_preparation_lot`:51](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L51) · [`receive`:136](../../../src/db/postgres_preparation_parts/create_material.rs#L136)
- **SELECT** [`inventory_asset_projection`:29](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L29) · [`received_preparation_lot`:30](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L30) · [`consume`:62](../../../src/db/postgres_preparation_parts/consume.rs#L62) · [`reverse_receipt`:321](../../../src/db/postgres_preparation_parts/create_material.rs#L321) · [`snapshot_inner`:146](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L146)
- **Bog‘liq kartalar** [BR-PREP-011](../rules/prep.md#br-prep-011) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-PREP-014](../rules/prep.md#br-prep-014) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-PADDON-012](../rules/paddon.md#br-paddon-012) · [BR-STOCK-001](../rules/stock.md#br-stock-001)

## DB-086

`mini_preparation_team_memberships` · TABLE

- **Yaratish** [`migrations/postgres/0229_preparation_teams.sql:9`](../../../migrations/postgres/0229_preparation_teams.sql#L9) `mini_preparation_team_memberships` · [`PRIMARY KEY`:10](../../../migrations/postgres/0229_preparation_teams.sql#L10) · [`REFERENCES`:11](../../../migrations/postgres/0229_preparation_teams.sql#L11) · [`CHECK`:18](../../../migrations/postgres/0229_preparation_teams.sql#L18)
- **O‘zgarishlar va indekslar** [`0229`:21](../../../migrations/postgres/0229_preparation_teams.sql#L21) · [`0240`:1](../../../migrations/postgres/0240_preparation_worker_apparatus.sql#L1)
- **SELECT** [`cutting_receipt_label`:204](../../../src/db/postgres_gscale_receipt.rs#L204) · [`worker_login_profile`:68](../../../src/db/postgres_preparation/worker_credentials.rs#L68) · [`set_worker_apparatus`:115](../../../src/db/postgres_preparation/workers.rs#L115) · [`create_worker`:191](../../../src/db/postgres_preparation/workers.rs#L191) · [`assign_team_worker`:309](../../../src/db/postgres_preparation/workers.rs#L309)
- **UPDATE** [`set_worker_apparatus`:137](../../../src/db/postgres_preparation/workers.rs#L137) · [`update_worker`:253](../../../src/db/postgres_preparation/workers.rs#L253) · [`assign_team_worker`:339](../../../src/db/postgres_preparation/workers.rs#L339) · [`deactivate_worker`:234](../../../src/db/postgres_worker.rs#L234)
- **Bog‘liq kartalar** [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-PREP-004](../rules/prep.md#br-prep-004) · [BR-PREP-005](../rules/prep.md#br-prep-005) · [BR-PREP-006](../rules/prep.md#br-prep-006) · [BR-PREP-007](../rules/prep.md#br-prep-007) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009)

## DB-087

`mini_preparation_teams` · TABLE

- **Yaratish** [`migrations/postgres/0229_preparation_teams.sql:3`](../../../migrations/postgres/0229_preparation_teams.sql#L3) `mini_preparation_teams` · [`PRIMARY KEY`:4](../../../migrations/postgres/0229_preparation_teams.sql#L4) · [`UNIQUE`:5](../../../migrations/postgres/0229_preparation_teams.sql#L5) · [`REFERENCES`:5](../../../migrations/postgres/0229_preparation_teams.sql#L5)
- **SELECT** [`replace_team_master`:362](../../../src/db/postgres_preparation/workers.rs#L362)
- **UPDATE** [`replace_team_master`:376](../../../src/db/postgres_preparation/workers.rs#L376)
- **Bog‘liq kartalar** [BR-PREP-007](../rules/prep.md#br-prep-007)

## DB-088

`mini_preparation_warehouse_history_names` · TABLE

- **Yaratish** [`migrations/postgres/0127_preparation_warehouse_management.sql:28`](../../../migrations/postgres/0127_preparation_warehouse_management.sql#L28) `mini_preparation_warehouse_history_names` · [`PRIMARY KEY`:29](../../../migrations/postgres/0127_preparation_warehouse_management.sql#L29) · [`REFERENCES`:29](../../../migrations/postgres/0127_preparation_warehouse_management.sql#L29)
- **DELETE** [`delete_owned_material`:363](../../../src/db/postgres_preparation/materials.rs#L363)
- **SELECT** [`material_stock`:65](../../../src/db/postgres_preparation/material_stock.rs#L65) · [`delete_child_warehouse`:173](../../../src/db/postgres_preparation/warehouses.rs#L173)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-016](../rules/prep.md#br-prep-016)

## DB-089

`mini_preparation_worker_credentials` · TABLE

- **Yaratish** [`migrations/postgres/0230_preparation_worker_credentials.sql:1`](../../../migrations/postgres/0230_preparation_worker_credentials.sql#L1) `mini_preparation_worker_credentials` · [`PRIMARY KEY`:2](../../../migrations/postgres/0230_preparation_worker_credentials.sql#L2) · [`REFERENCES`:2](../../../migrations/postgres/0230_preparation_worker_credentials.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0230_preparation_worker_credentials.sql#L3)
- **O‘zgarishlar va indekslar** [`0238`:1](../../../migrations/postgres/0238_preparation_worker_code_visibility.sql#L1)
- **INSERT** [`worker_login_profile`:88](../../../src/db/postgres_preparation/worker_credentials.rs#L88)
- **SELECT** [`cutting_receipt_label`:207](../../../src/db/postgres_gscale_receipt.rs#L207) · [`worker_login_profile`:70](../../../src/db/postgres_preparation/worker_credentials.rs#L70) · [`preparation_worker_credentials`:159](../../../src/db/postgres_preparation/worker_credentials.rs#L159)
- **UPDATE** [`worker_login_profile`:115](../../../src/db/postgres_preparation/worker_credentials.rs#L115) · [`remember_preparation_worker_code`:189](../../../src/db/postgres_preparation/worker_credentials.rs#L189)
- **Bog‘liq kartalar** [BR-ACCESS-013](../rules/access.md#br-access-013) · [BR-PREP-005](../rules/prep.md#br-prep-005) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009)

## DB-090

`mini_print_preflight_holds` · TABLE

- **Yaratish** [`migrations/postgres/0120_print_preflight_holds.sql:1`](../../../migrations/postgres/0120_print_preflight_holds.sql#L1) `mini_print_preflight_holds` · [`PRIMARY KEY`:2](../../../migrations/postgres/0120_print_preflight_holds.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0120_print_preflight_holds.sql#L3) · [`CHECK`:14](../../../migrations/postgres/0120_print_preflight_holds.sql#L14)
- **O‘zgarishlar va indekslar** [`0120`:26](../../../migrations/postgres/0120_print_preflight_holds.sql#L26) · [`0121`:23](../../../migrations/postgres/0121_print_preflight_order_status.sql#L23) · [`0157`:1](../../../migrations/postgres/0157_print_preflight_revision.sql#L1)
- **DELETE** [`reset_all_orders`:265](../../../src/db/postgres_order_reset_parts/part_01.rs#L265)
- **INSERT** [`put_with_event`:109](../../../src/db/postgres_production_map/print_preflight.rs#L109)
- **SELECT** [`reset_all_orders`:370](../../../src/db/postgres_order_reset_parts/part_01.rs#L370) · [`order_list_catalog_tx`:174](../../../src/db/postgres_preparation/orders.rs#L174) · [`save_order_control_state_tx`:15](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L15) · [`prepare`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) · [`commit_once`:130](../../../src/db/postgres_production_map/sequence_move.rs#L130)
- **UPDATE** [`save`:469](../../../src/db/postgres_mini_order/order_edit.rs#L469) · [`update_with_event_checked`:200](../../../src/db/postgres_production_map/print_preflight.rs#L200)
- **UPDATE (order-edit)** [`save`:469](../../../src/db/postgres_mini_order/order_edit.rs#L469)
- **Bog‘liq kartalar** [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-RUN-002](../rules/run.md#br-run-002) · [BR-RUN-003](../rules/run.md#br-run-003) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-002](../rules/map.md#br-map-002) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PREP-002](../rules/prep.md#br-prep-002)

## DB-091

`mini_production_map_edges` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:167`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L167) `mini_production_map_edges` · [`REFERENCES`:168](../../../migrations/postgres/0001_mini_erp_foundation.sql#L168) · [`PRIMARY KEY`:174](../../../migrations/postgres/0001_mini_erp_foundation.sql#L174) · [`CHECK`:175](../../../migrations/postgres/0001_mini_erp_foundation.sql#L175)
- **O‘zgarishlar va indekslar** [`0001`:1172](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1172)
- **DELETE** [`mirror_map_graph_tx`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202)
- **INSERT** [`mirror_map_graph_tx`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255)
- **Bog‘liq kartalar** [BR-MAP-001](../rules/map.md#br-map-001) · [BR-MAP-002](../rules/map.md#br-map-002) · [BR-MAP-006](../rules/map.md#br-map-006) · [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-010](../rules/map.md#br-map-010) · [BR-MAP-015](../rules/map.md#br-map-015)
