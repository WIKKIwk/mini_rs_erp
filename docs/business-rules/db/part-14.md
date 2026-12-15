# SQL · DB-170 – DB-174

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-170

`mini_waste_warehouse_balances` · VIEW

- **Yaratish** [`migrations/postgres/0210_waste_warehouses.sql:23`](../../../migrations/postgres/0210_waste_warehouses.sql#L23) `mini_waste_warehouse_balances`
- **SELECT** [`warehouses`:70](../../../src/db/postgres_waste_bins/warehouse.rs#L70)
- **Bog‘liq kartalar** [BR-WASTE-008](../rules/waste.md#br-waste-008)

## DB-171

`mini_waste_warehouse_receipts` · TABLE

- **Yaratish** [`migrations/postgres/0210_waste_warehouses.sql:7`](../../../migrations/postgres/0210_waste_warehouses.sql#L7) `mini_waste_warehouse_receipts` · [`PRIMARY KEY`:8](../../../migrations/postgres/0210_waste_warehouses.sql#L8) · [`REFERENCES`:8](../../../migrations/postgres/0210_waste_warehouses.sql#L8) · [`CHECK`:10](../../../migrations/postgres/0210_waste_warehouses.sql#L10)
- **O‘zgarishlar va indekslar** [`0210`:16](../../../migrations/postgres/0210_waste_warehouses.sql#L16)
- **INSERT** [`stock_receipt`:46](../../../src/db/postgres_waste_bins/warehouse.rs#L46)
- **SELECT** [`delete_warehouse`:139](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L139) · [`CYCLES`:36](../../../src/db/postgres_waste_bins/read.rs#L36)
- **Bog‘liq kartalar** [BR-WASTE-002](../rules/waste.md#br-waste-002) · [BR-WASTE-008](../rules/waste.md#br-waste-008) · [BR-STOCK-010](../rules/stock.md#br-stock-010)

## DB-172

`mini_worker_groups` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:220`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L220) `mini_worker_groups` · [`PRIMARY KEY`:233](../../../migrations/postgres/0001_mini_erp_foundation.sql#L233) · [`CHECK`:234](../../../migrations/postgres/0001_mini_erp_foundation.sql#L234)
- **O‘zgarishlar va indekslar** [`0001`:244](../../../migrations/postgres/0001_mini_erp_foundation.sql#L244) · [`0063`:11](../../../migrations/postgres/0063_canonical_apparatus_reference_ids.sql#L11) · [`0065`:235](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L235) · [`0066`:776](../../../migrations/postgres/0066_canonical_authority_remainder.sql#L776)
- **INSERT** [`save_group`:190](../../../src/db/postgres_worker_group.rs#L190)
- **Bog‘liq kartalar** [BR-MACHINE-006](../rules/machine.md#br-machine-006)

## DB-173

`mini_worker_identity_aliases` · TABLE

- **Yaratish** [`migrations/postgres/0020_worker_identity_lifecycle.sql:22`](../../../migrations/postgres/0020_worker_identity_lifecycle.sql#L22) `mini_worker_identity_aliases` · [`PRIMARY KEY`:23](../../../migrations/postgres/0020_worker_identity_lifecycle.sql#L23) · [`REFERENCES`:25](../../../migrations/postgres/0020_worker_identity_lifecycle.sql#L25) · [`CHECK`:34](../../../migrations/postgres/0020_worker_identity_lifecycle.sql#L34)
- **O‘zgarishlar va indekslar** [`0020`:41](../../../migrations/postgres/0020_worker_identity_lifecycle.sql#L41)
- **INSERT** [`sync_phone_alias`:283](../../../src/db/postgres_worker.rs#L283)
- **SELECT** [`correct_progress_batch`:240](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L240) · [`load_wip_progress_batches`:99](../../../src/db/postgres_production_map/wip/query_helpers.rs#L99) · [`sync_phone_alias`:289](../../../src/db/postgres_worker.rs#L289)
- **UPDATE** [`deactivate_worker`:246](../../../src/db/postgres_worker.rs#L246) · [`sync_phone_alias`:266](../../../src/db/postgres_worker.rs#L266)
- **Bog‘liq kartalar** [BR-ACCESS-010](../rules/access.md#br-access-010) · [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-QR-003](../rules/qr.md#br-qr-003) · [BR-HISTORY-001](../rules/history.md#br-history-001)

## DB-174

`mini_workers` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:202`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L202) `mini_workers` · [`PRIMARY KEY`:203](../../../migrations/postgres/0001_mini_erp_foundation.sql#L203) · [`CHECK`:210](../../../migrations/postgres/0001_mini_erp_foundation.sql#L210) · [`UNIQUE`:214](../../../migrations/postgres/0001_mini_erp_foundation.sql#L214)
- **O‘zgarishlar va indekslar** [`0001`:217](../../../migrations/postgres/0001_mini_erp_foundation.sql#L217) · [`0003`:144](../../../migrations/postgres/0003_erp_data_integrity.sql#L144) · [`0020`:3](../../../migrations/postgres/0020_worker_identity_lifecycle.sql#L3) · [`0228`:1](../../../migrations/postgres/0228_preparation_worker_ownership.sql#L1) · [`0229`:1](../../../migrations/postgres/0229_preparation_teams.sql#L1)
- **INSERT** [`create_worker`:175](../../../src/db/postgres_preparation/workers.rs#L175) · [`upsert_worker`:88](../../../src/db/postgres_worker.rs#L88)
- **SELECT** [`cutting_receipt_label`:206](../../../src/db/postgres_gscale_receipt.rs#L206) · [`worker_login_profile`:67](../../../src/db/postgres_preparation/worker_credentials.rs#L67) · [`preparation_worker_credentials`:160](../../../src/db/postgres_preparation/worker_credentials.rs#L160) · [`set_worker_apparatus`:116](../../../src/db/postgres_preparation/workers.rs#L116) · [`create_worker`:190](../../../src/db/postgres_preparation/workers.rs#L190) · [`ensure_workers_active`:118](../../../src/db/postgres_worker_group.rs#L118)
- **UPDATE** [`update_worker`:241](../../../src/db/postgres_preparation/workers.rs#L241) · [`update_worker_phone`:182](../../../src/db/postgres_worker.rs#L182) · [`deactivate_worker`:220](../../../src/db/postgres_worker.rs#L220)
- **Bog‘liq kartalar** [BR-ACCESS-010](../rules/access.md#br-access-010) · [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-ACCESS-013](../rules/access.md#br-access-013) · [BR-MACHINE-006](../rules/machine.md#br-machine-006) · [BR-PREP-004](../rules/prep.md#br-prep-004) · [BR-PREP-005](../rules/prep.md#br-prep-005) · [BR-PREP-006](../rules/prep.md#br-prep-006) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009)
