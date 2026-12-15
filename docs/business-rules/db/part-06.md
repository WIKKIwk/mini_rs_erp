# SQL · DB-066 – DB-078

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-066

`mini_pending_orders` · TABLE

- **Yaratish** [`migrations/postgres/0111_telegram_pending_orders.sql:1`](../../../migrations/postgres/0111_telegram_pending_orders.sql#L1) `mini_pending_orders` · [`PRIMARY KEY`:2](../../../migrations/postgres/0111_telegram_pending_orders.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0111_telegram_pending_orders.sql#L3) · [`CHECK`:10](../../../migrations/postgres/0111_telegram_pending_orders.sql#L10)
- **O‘zgarishlar va indekslar** [`0111`:14](../../../migrations/postgres/0111_telegram_pending_orders.sql#L14)
- **DELETE** [`reset_all_orders`:331](../../../src/db/postgres_order_reset_parts/part_01.rs#L331)
- **INSERT** [`create`:40](../../../src/db/postgres_production_map/pending_orders.rs#L40)
- **SELECT** [`reset_all_orders`:363](../../../src/db/postgres_order_reset_parts/part_01.rs#L363) · [`list`:53](../../../src/db/postgres_production_map/pending_orders.rs#L53) · [`complete`:97](../../../src/db/postgres_production_map/pending_orders.rs#L97)
- **UPDATE** [`complete`:162](../../../src/db/postgres_production_map/pending_orders.rs#L162)
- **Bog‘liq kartalar** [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-MAP-014](../rules/map.md#br-map-014) · [BR-MAP-015](../rules/map.md#br-map-015)

## DB-067

`mini_preparation_allocations` · TABLE

- **Yaratish** [`migrations/postgres/0093_preparation_master.sql:49`](../../../migrations/postgres/0093_preparation_master.sql#L49) `mini_preparation_allocations` · [`REFERENCES`:50](../../../migrations/postgres/0093_preparation_master.sql#L50) · [`CHECK`:52](../../../migrations/postgres/0093_preparation_master.sql#L52) · [`PRIMARY KEY`:53](../../../migrations/postgres/0093_preparation_master.sql#L53)
- **O‘zgarishlar va indekslar** [`0093`:60](../../../migrations/postgres/0093_preparation_master.sql#L60)
- **INSERT** [`consume`:143](../../../src/db/postgres_preparation_parts/consume.rs#L143)
- **SELECT** [`reverse_receipt`:285](../../../src/db/postgres_preparation_parts/create_material.rs#L285)
- **Bog‘liq kartalar** [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-PREP-014](../rules/prep.md#br-prep-014)

## DB-068

`mini_preparation_apparatus_settings` · TABLE

- **Yaratish** [`migrations/postgres/0227_preparation_apparatus_settings.sql:1`](../../../migrations/postgres/0227_preparation_apparatus_settings.sql#L1) `mini_preparation_apparatus_settings` · [`PRIMARY KEY`:2](../../../migrations/postgres/0227_preparation_apparatus_settings.sql#L2) · [`REFERENCES`:2](../../../migrations/postgres/0227_preparation_apparatus_settings.sql#L2) · [`CHECK`:3](../../../migrations/postgres/0227_preparation_apparatus_settings.sql#L3)
- **INSERT** [`save_apparatus_settings`:29](../../../src/db/postgres_preparation/apparatus_settings.rs#L29)
- **SELECT** [`legacy_rezka_layout`:65](../../../src/db/postgres_preparation/guided_rezka.rs#L65) · [`require_worker_settings`:444](../../../src/db/postgres_preparation/workers.rs#L444)
- **Bog‘liq kartalar** [BR-PREP-003](../rules/prep.md#br-prep-003) · [BR-CUT-001](../rules/cut.md#br-cut-001) · [BR-CUT-010](../rules/cut.md#br-cut-010)

## DB-069

`mini_preparation_cutting_events` · TABLE

- **Yaratish** [`migrations/postgres/0231_preparation_cutting_work.sql:27`](../../../migrations/postgres/0231_preparation_cutting_work.sql#L27) `mini_preparation_cutting_events` · [`REFERENCES`:28](../../../migrations/postgres/0231_preparation_cutting_work.sql#L28) · [`CHECK`:32](../../../migrations/postgres/0231_preparation_cutting_work.sql#L32) · [`PRIMARY KEY`:35](../../../migrations/postgres/0231_preparation_cutting_work.sql#L35) · [`UNIQUE`:36](../../../migrations/postgres/0231_preparation_cutting_work.sql#L36)
- **O‘zgarishlar va indekslar** [`0241`:22](../../../migrations/postgres/0241_preparation_cutting_controls.sql#L22)
- **INSERT** [`control_cutting_job`:830](../../../src/db/postgres_preparation/cutting_work.rs#L830) · [`apply_cutting_command`:1087](../../../src/db/postgres_preparation/cutting_work.rs#L1087)
- **SELECT** [`cutting_history`:891](../../../src/db/postgres_preparation/cutting_work.rs#L891) · [`apply_cutting_command`:1011](../../../src/db/postgres_preparation/cutting_work.rs#L1011)
- **Bog‘liq kartalar** [BR-CUT-004](../rules/cut.md#br-cut-004) · [BR-CUT-005](../rules/cut.md#br-cut-005) · [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-CUT-007](../rules/cut.md#br-cut-007) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-011](../rules/cut.md#br-cut-011)

## DB-070

`mini_preparation_cutting_jobs` · TABLE

- **Yaratish** [`migrations/postgres/0231_preparation_cutting_work.sql:1`](../../../migrations/postgres/0231_preparation_cutting_work.sql#L1) `mini_preparation_cutting_jobs` · [`PRIMARY KEY`:2](../../../migrations/postgres/0231_preparation_cutting_work.sql#L2) · [`REFERENCES`:3](../../../migrations/postgres/0231_preparation_cutting_work.sql#L3) · [`CHECK`:9](../../../migrations/postgres/0231_preparation_cutting_work.sql#L9) · [`UNIQUE`:15](../../../migrations/postgres/0231_preparation_cutting_work.sql#L15)
- **O‘zgarishlar va indekslar** [`0231`:20](../../../migrations/postgres/0231_preparation_cutting_work.sql#L20) · [`0234`:1](../../../migrations/postgres/0234_preparation_cutting_sequence.sql#L1) · [`0241`:1](../../../migrations/postgres/0241_preparation_cutting_controls.sql#L1)
- **INSERT** [`submit_cutting_job`:501](../../../src/db/postgres_preparation/cutting_work.rs#L501)
- **SELECT** [`cutting_receipt_label`:203](../../../src/db/postgres_gscale_receipt.rs#L203) · [`submit_cutting_job`:457](../../../src/db/postgres_preparation/cutting_work.rs#L457) · [`daily_cutting_remainders`:975](../../../src/db/postgres_preparation/cutting_work.rs#L975) · [`legacy_rezka_layout`:26](../../../src/db/postgres_preparation/guided_rezka.rs#L26) · [`mini_preparation_cutting_jobs`:85](../../../src/db/postgres_preparation/production_journal.sql#L85) · [`worker_has_active_cutting`:399](../../../src/db/postgres_preparation/workers.rs#L399)
- **UPDATE** [`save_cutting_plan`:421](../../../src/db/postgres_preparation/cutting_work.rs#L421) · [`submit_cutting_job`:490](../../../src/db/postgres_preparation/cutting_work.rs#L490) · [`move_cutting_sequence`:719](../../../src/db/postgres_preparation/cutting_work.rs#L719) · [`control_cutting_job`:824](../../../src/db/postgres_preparation/cutting_work.rs#L824) · [`apply_cutting_command`:1073](../../../src/db/postgres_preparation/cutting_work.rs#L1073)
- **Bog‘liq kartalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-PREP-006](../rules/prep.md#br-prep-006) · [BR-CUT-001](../rules/cut.md#br-cut-001) · [BR-CUT-002](../rules/cut.md#br-cut-002) · [BR-CUT-003](../rules/cut.md#br-cut-003) · [BR-CUT-004](../rules/cut.md#br-cut-004) · [BR-CUT-005](../rules/cut.md#br-cut-005) · [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-CUT-007](../rules/cut.md#br-cut-007) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009) · [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-CUT-011](../rules/cut.md#br-cut-011) · [BR-SYNC-009](../rules/sync.md#br-sync-009)

## DB-071

`mini_preparation_cutting_plan_edits` · TABLE

- **Yaratish** [`migrations/postgres/0235_preparation_cutting_plan_edits.sql:1`](../../../migrations/postgres/0235_preparation_cutting_plan_edits.sql#L1) `mini_preparation_cutting_plan_edits` · [`REFERENCES`:2](../../../migrations/postgres/0235_preparation_cutting_plan_edits.sql#L2) · [`CHECK`:3](../../../migrations/postgres/0235_preparation_cutting_plan_edits.sql#L3) · [`PRIMARY KEY`:10](../../../migrations/postgres/0235_preparation_cutting_plan_edits.sql#L10) · [`UNIQUE`:11](../../../migrations/postgres/0235_preparation_cutting_plan_edits.sql#L11)
- **INSERT** [`save_cutting_plan`:424](../../../src/db/postgres_preparation/cutting_work.rs#L424)
- **SELECT** [`edit_cutting_plan`:538](../../../src/db/postgres_preparation/cutting_work.rs#L538)
- **Bog‘liq kartalar** [BR-CUT-002](../rules/cut.md#br-cut-002)

## DB-072

`mini_preparation_formula_revisions` · TABLE

- **Yaratish** [`migrations/postgres/0188_preparation_formula_revisions.sql:9`](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L9) `mini_preparation_formula_revisions` · [`PRIMARY KEY`:10](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L10) · [`REFERENCES`:11](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L11) · [`CHECK`:12](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L12) · [`UNIQUE`:14](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L14)
- **O‘zgarishlar va indekslar** [`0188`:17](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L17) · [`0233`:3](../../../migrations/postgres/0233_preparation_recipe_additives.sql#L3)
- **INSERT** [`recipe_revision`:107](../../../src/db/postgres_preparation/formula_revisions.rs#L107)
- **SELECT** [`recipe_revision`:95](../../../src/db/postgres_preparation/formula_revisions.rs#L95) · [`select_formula_variant`:145](../../../src/db/postgres_preparation/formula_variant_orders.rs#L145)
- **Bog‘liq kartalar** [BR-FORMULA-004](../rules/formula.md#br-formula-004) · [BR-FORMULA-008](../rules/formula.md#br-formula-008)

## DB-073

`mini_preparation_formula_sets` · TABLE

- **Yaratish** [`migrations/postgres/0158_preparation_formula_sets.sql:34`](../../../migrations/postgres/0158_preparation_formula_sets.sql#L34) `mini_preparation_formula_sets` · [`PRIMARY KEY`:35](../../../migrations/postgres/0158_preparation_formula_sets.sql#L35) · [`CHECK`:36](../../../migrations/postgres/0158_preparation_formula_sets.sql#L36) · [`REFERENCES`:37](../../../migrations/postgres/0158_preparation_formula_sets.sql#L37) · [`UNIQUE`:42](../../../migrations/postgres/0158_preparation_formula_sets.sql#L42)
- **O‘zgarishlar va indekslar** [`0158`:45](../../../migrations/postgres/0158_preparation_formula_sets.sql#L45)
- **SELECT** [`formula_set_rows`:71](../../../src/db/postgres_preparation/formula_sets.rs#L71)
- **UPDATE** [`rename_formula_set`:97](../../../src/db/postgres_preparation/formula_sets.rs#L97)
- **Bog‘liq kartalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-003](../rules/formula.md#br-formula-003)

## DB-074

`mini_preparation_formula_variants` · TABLE

- **Yaratish** [`migrations/postgres/0160_preparation_formula_variants.sql:4`](../../../migrations/postgres/0160_preparation_formula_variants.sql#L4) `mini_preparation_formula_variants` · [`PRIMARY KEY`:5](../../../migrations/postgres/0160_preparation_formula_variants.sql#L5) · [`REFERENCES`:6](../../../migrations/postgres/0160_preparation_formula_variants.sql#L6) · [`CHECK`:7](../../../migrations/postgres/0160_preparation_formula_variants.sql#L7) · [`UNIQUE`:13](../../../migrations/postgres/0160_preparation_formula_variants.sql#L13)
- **O‘zgarishlar va indekslar** [`0160`:15](../../../migrations/postgres/0160_preparation_formula_variants.sql#L15) · [`0176`:19](../../../migrations/postgres/0176_preparation_recipe_codes.sql#L19) · [`0188`:5](../../../migrations/postgres/0188_preparation_formula_revisions.sql#L5) · [`0190`:4](../../../migrations/postgres/0190_preparation_shared_order_recipes.sql#L4) · [`0214`:6](../../../migrations/postgres/0214_preparation_formula_live.sql#L6) · [`0233`:1](../../../migrations/postgres/0233_preparation_recipe_additives.sql#L1)
- **INSERT** [`reuse_formula_variant_in_order`:213](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L213) · [`create_formula_variant`:100](../../../src/db/postgres_preparation/formula_variants.rs#L100)
- **SELECT** [`formula_orders`:15](../../../src/db/postgres_preparation/formula_orders.rs#L15) · [`pin_order_recipe`:179](../../../src/db/postgres_preparation/formula_revisions.rs#L179) · [`available_formula_variants`:21](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L21) · [`create_formula_variant`:82](../../../src/db/postgres_preparation/formula_variants.rs#L82)
- **UPDATE** [`rename_formula_variant`:214](../../../src/db/postgres_preparation/formula_variant_orders.rs#L214) · [`update_recipe_additives`:86](../../../src/db/postgres_preparation/order_formula_contents.rs#L86)
- **Bog‘liq kartalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-003](../rules/formula.md#br-formula-003) · [BR-FORMULA-004](../rules/formula.md#br-formula-004) · [BR-FORMULA-005](../rules/formula.md#br-formula-005) · [BR-FORMULA-006](../rules/formula.md#br-formula-006)

## DB-075

`mini_preparation_formulas` · TABLE

- **Yaratish** [`migrations/postgres/0106_preparation_formulas.sql:7`](../../../migrations/postgres/0106_preparation_formulas.sql#L7) `mini_preparation_formulas` · [`REFERENCES`:8](../../../migrations/postgres/0106_preparation_formulas.sql#L8) · [`CHECK`:9](../../../migrations/postgres/0106_preparation_formulas.sql#L9) · [`PRIMARY KEY`:13](../../../migrations/postgres/0106_preparation_formulas.sql#L13)
- **O‘zgarishlar va indekslar** [`0106`:15](../../../migrations/postgres/0106_preparation_formulas.sql#L15) · [`0107`:6](../../../migrations/postgres/0107_preparation_formula_names.sql#L6) · [`0109`:8](../../../migrations/postgres/0109_preparation_formula_material_scope.sql#L8) · [`0158`:59](../../../migrations/postgres/0158_preparation_formula_sets.sql#L59) · [`0159`:6](../../../migrations/postgres/0159_preparation_screw_shares.sql#L6) · [`0160`:29](../../../migrations/postgres/0160_preparation_formula_variants.sql#L29) · [`0175`:19](../../../migrations/postgres/0175_preparation_formula_codes.sql#L19)
- **DELETE** [`delete_formula_in_order`:311](../../../src/db/postgres_preparation_parts/consume.rs#L311)
- **INSERT** [`reuse_formula_variant_in_order`:221](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L221) · [`upsert_formula_in_order`:191](../../../src/db/postgres_preparation_parts/consume.rs#L191)
- **SELECT** [`formula_orders`:14](../../../src/db/postgres_preparation/formula_orders.rs#L14) · [`update_formula_shares_in_order`:67](../../../src/db/postgres_preparation/formula_shares.rs#L67) · [`reuse_formula_variant_in_order`:149](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L149) · [`delete_owned_material`:342](../../../src/db/postgres_preparation/materials.rs#L342) · [`upsert_formula_in_order`:193](../../../src/db/postgres_preparation_parts/consume.rs#L193)
- **UPDATE** [`update_formula_shares_in_order`:88](../../../src/db/postgres_preparation/formula_shares.rs#L88) · [`rename_owned_material`:116](../../../src/db/postgres_preparation/materials.rs#L116) · [`update_saved_formula_variant`:81](../../../src/db/postgres_preparation/saved_formulas.rs#L81)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-002](../rules/formula.md#br-formula-002) · [BR-FORMULA-005](../rules/formula.md#br-formula-005) · [BR-FORMULA-006](../rules/formula.md#br-formula-006)

## DB-076

`mini_preparation_material_responsibilities` · TABLE

- **Yaratish** [`migrations/postgres/0108_preparation_material_responsibilities.sql:7`](../../../migrations/postgres/0108_preparation_material_responsibilities.sql#L7) `mini_preparation_material_responsibilities` · [`CHECK`:8](../../../migrations/postgres/0108_preparation_material_responsibilities.sql#L8) · [`PRIMARY KEY`:13](../../../migrations/postgres/0108_preparation_material_responsibilities.sql#L13)
- **O‘zgarishlar va indekslar** [`0108`:15](../../../migrations/postgres/0108_preparation_material_responsibilities.sql#L15)
- **DELETE** [`unassign_responsibility`:59](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L59)
- **INSERT** [`assign_responsibility`:37](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L37)
- **SELECT** [`resolve_cutting_plan`:223](../../../src/db/postgres_preparation/cutting_work.rs#L223) · [`formula_orders`:16](../../../src/db/postgres_preparation/formula_orders.rs#L16) · [`order_list_catalog_tx`:98](../../../src/db/postgres_preparation/orders.rs#L98) · [`snapshot_inner`:263](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L263)
- **Bog‘liq kartalar** [BR-PREP-001](../rules/prep.md#br-prep-001) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-CUT-001](../rules/cut.md#br-cut-001) · [BR-CUT-012](../rules/cut.md#br-cut-012) · [BR-FORMULA-001](../rules/formula.md#br-formula-001)

## DB-077

`mini_preparation_material_warehouse_scopes` · TABLE

- **Yaratish** [`migrations/postgres/0117_preparation_material_warehouse_scopes.sql:7`](../../../migrations/postgres/0117_preparation_material_warehouse_scopes.sql#L7) `mini_preparation_material_warehouse_scopes` · [`REFERENCES`:9](../../../migrations/postgres/0117_preparation_material_warehouse_scopes.sql#L9) · [`CHECK`:21](../../../migrations/postgres/0117_preparation_material_warehouse_scopes.sql#L21) · [`PRIMARY KEY`:24](../../../migrations/postgres/0117_preparation_material_warehouse_scopes.sql#L24)
- **O‘zgarishlar va indekslar** [`0117`:27](../../../migrations/postgres/0117_preparation_material_warehouse_scopes.sql#L27) · [`0221`:43](../../../migrations/postgres/0221_material_warehouse_versions.sql#L43)
- **INSERT** [`update_owned_material_warehouses`:273](../../../src/db/postgres_preparation/materials.rs#L273) · [`create_material`:57](../../../src/db/postgres_preparation_parts/create_material.rs#L57)
- **SELECT** [`ensure_raw_material_destination_scope_tx`:35](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L35) · [`material_warehouse_options`:21](../../../src/db/postgres_preparation/materials.rs#L21) · [`delete_child_warehouse`:158](../../../src/db/postgres_preparation/warehouses.rs#L158) · [`snapshot_inner`:97](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L97)
- **UPDATE** [`update_owned_material_warehouses`:261](../../../src/db/postgres_preparation/materials.rs#L261)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-STOCK-004](../rules/stock.md#br-stock-004)

## DB-078

`mini_preparation_materials` · TABLE

- **Yaratish** [`migrations/postgres/0093_preparation_master.sql:14`](../../../migrations/postgres/0093_preparation_master.sql#L14) `mini_preparation_materials` · [`PRIMARY KEY`:15](../../../migrations/postgres/0093_preparation_master.sql#L15) · [`REFERENCES`:15](../../../migrations/postgres/0093_preparation_master.sql#L15) · [`UNIQUE`:18](../../../migrations/postgres/0093_preparation_master.sql#L18) · [`CHECK`:19](../../../migrations/postgres/0093_preparation_master.sql#L19)
- **O‘zgarishlar va indekslar** [`0115`:7](../../../migrations/postgres/0115_preparation_material_warehouse_scope.sql#L7) · [`0221`:1](../../../migrations/postgres/0221_material_warehouse_versions.sql#L1)
- **DELETE** [`delete_owned_material`:372](../../../src/db/postgres_preparation/materials.rs#L372)
- **INSERT** [`create_material`:46](../../../src/db/postgres_preparation_parts/create_material.rs#L46)
- **SELECT** [`ensure_raw_material_destination_scope_tx`:45](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L45) · [`material_warehouse_options`:45](../../../src/db/postgres_preparation/materials.rs#L45) · [`received_preparation_lot`:15](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L15) · [`delete_child_warehouse`:159](../../../src/db/postgres_preparation/warehouses.rs#L159) · [`create_material`:26](../../../src/db/postgres_preparation_parts/create_material.rs#L26) · [`snapshot_inner`:113](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L113)
- **UPDATE** [`rename_owned_material`:100](../../../src/db/postgres_preparation/materials.rs#L100) · [`update_owned_material_warehouses`:295](../../../src/db/postgres_preparation/materials.rs#L295)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-STOCK-004](../rules/stock.md#br-stock-004)
