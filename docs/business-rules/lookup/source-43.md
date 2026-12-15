# Manbalar · 43

[Indeks](../INDEX.md) · [Manbalar](../SOURCES.md) · [Matritsa](../TESTS.md) · [Oldingi](source-42.md) · [Keyingi](source-44.md)

## SRC-0883

[`src/db/postgres_worker.rs`](../../../src/db/postgres_worker.rs)

- Karta · [80](../../../src/db/postgres_worker.rs#L80), [175](../../../src/db/postgres_worker.rs#L175), [259](../../../src/db/postgres_worker.rs#L259) → [BR-ACCESS-010](../rules/access.md#br-access-010)
- Tranzaksiya · [84](../../../src/db/postgres_worker.rs#L84), [90](../../../src/db/postgres_worker.rs#L90), [113](../../../src/db/postgres_worker.rs#L113) → [BR-ACCESS-010](../rules/access.md#br-access-010)
- SQL · [88](../../../src/db/postgres_worker.rs#L88), [182](../../../src/db/postgres_worker.rs#L182), [266](../../../src/db/postgres_worker.rs#L266), [283](../../../src/db/postgres_worker.rs#L283), [289](../../../src/db/postgres_worker.rs#L289) → [BR-ACCESS-010](../rules/access.md#br-access-010)
- Karta · [210](../../../src/db/postgres_worker.rs#L210) → [BR-ACCESS-011](../rules/access.md#br-access-011)
- Tranzaksiya · [213](../../../src/db/postgres_worker.rs#L213), [254](../../../src/db/postgres_worker.rs#L254) → [BR-ACCESS-011](../rules/access.md#br-access-011)
- SQL · [220](../../../src/db/postgres_worker.rs#L220), [234](../../../src/db/postgres_worker.rs#L234), [246](../../../src/db/postgres_worker.rs#L246) → [BR-ACCESS-011](../rules/access.md#br-access-011)

## SRC-0884

[`src/db/postgres_worker_group.rs`](../../../src/db/postgres_worker_group.rs)

- Karta · [36](../../../src/db/postgres_worker_group.rs#L36), [45](../../../src/db/postgres_worker_group.rs#L45), [103](../../../src/db/postgres_worker_group.rs#L103) → [BR-MACHINE-006](../rules/machine.md#br-machine-006)
- Tranzaksiya · [42](../../../src/db/postgres_worker_group.rs#L42), [53](../../../src/db/postgres_worker_group.rs#L53), [195](../../../src/db/postgres_worker_group.rs#L195) → [BR-MACHINE-006](../rules/machine.md#br-machine-006)
- Karta · [59](../../../src/db/postgres_worker_group.rs#L59) → [BR-ACCESS-011](../rules/access.md#br-access-011)
- Karta, Tranzaksiya · [74](../../../src/db/postgres_worker_group.rs#L74) → [BR-MACHINE-006](../rules/machine.md#br-machine-006)
- SQL · [118](../../../src/db/postgres_worker_group.rs#L118), [193](../../../src/db/postgres_worker_group.rs#L193) → [BR-MACHINE-006](../rules/machine.md#br-machine-006)
- Karta, SQL · [190](../../../src/db/postgres_worker_group.rs#L190) → [BR-MACHINE-006](../rules/machine.md#br-machine-006)

## SRC-0885

[`src/google_sheets.rs`](../../../src/google_sheets.rs)

- Karta · [318](../../../src/google_sheets.rs#L318) → [BR-MAP-016](../rules/map.md#br-map-016)

## SRC-0886

[`src/google_sheets/rows.rs`](../../../src/google_sheets/rows.rs)

- Karta · [17](../../../src/google_sheets/rows.rs#L17), [92](../../../src/google_sheets/rows.rs#L92) → [BR-MAP-016](../rules/map.md#br-map-016)

## SRC-0887

[`src/http/handlers/admin/calculate_materials.rs`](../../../src/http/handlers/admin/calculate_materials.rs)

- Handler, Karta · [19](../../../src/http/handlers/admin/calculate_materials.rs#L19) → [BR-CALC-007](../rules/calc.md#br-calc-007)
- Handler, Karta · [40](../../../src/http/handlers/admin/calculate_materials.rs#L40) → [BR-CALC-006](../rules/calc.md#br-calc-006)
- Karta · [106](../../../src/http/handlers/admin/calculate_materials.rs#L106) → [BR-CALC-006](../rules/calc.md#br-calc-006)

## SRC-0888

[`src/http/handlers/admin/combos.rs`](../../../src/http/handlers/admin/combos.rs)

- Karta · [34](../../../src/http/handlers/admin/combos.rs#L34), [66](../../../src/http/handlers/admin/combos.rs#L66) → [BR-PLAN-008](../rules/plan.md#br-plan-008)
- Handler · [89](../../../src/http/handlers/admin/combos.rs#L89) → [BR-PLAN-005](../rules/plan.md#br-plan-005) · [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-PLAN-007](../rules/plan.md#br-plan-007)
- Karta · [97](../../../src/http/handlers/admin/combos.rs#L97) → [BR-PLAN-006](../rules/plan.md#br-plan-006)
- Karta · [139](../../../src/http/handlers/admin/combos.rs#L139), [205](../../../src/http/handlers/admin/combos.rs#L205) → [BR-PLAN-007](../rules/plan.md#br-plan-007)

## SRC-0889

[`src/http/handlers/admin/customers.rs`](../../../src/http/handlers/admin/customers.rs)

- Handler · [6](../../../src/http/handlers/admin/customers.rs#L6) → [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)
- Karta · [34](../../../src/http/handlers/admin/customers.rs#L34) → [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)
- Handler, Karta · [51](../../../src/http/handlers/admin/customers.rs#L51), [119](../../../src/http/handlers/admin/customers.rs#L119) → [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)
- Handler, Karta · [73](../../../src/http/handlers/admin/customers.rs#L73), [216](../../../src/http/handlers/admin/customers.rs#L216) → [BR-ACCESS-012](../rules/access.md#br-access-012)
- Handler · [144](../../../src/http/handlers/admin/customers.rs#L144), [165](../../../src/http/handlers/admin/customers.rs#L165), [192](../../../src/http/handlers/admin/customers.rs#L192) → [BR-ACCESS-012](../rules/access.md#br-access-012)
- Karta · [281](../../../src/http/handlers/admin/customers.rs#L281), [349](../../../src/http/handlers/admin/customers.rs#L349) → [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)
- Handler · [281](../../../src/http/handlers/admin/customers.rs#L281) → [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-002](../rules/catalog.md#br-catalog-002)
- Karta · [390](../../../src/http/handlers/admin/customers.rs#L390) → [BR-CATALOG-002](../rules/catalog.md#br-catalog-002)
- Handler, Karta · [460](../../../src/http/handlers/admin/customers.rs#L460) → [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## SRC-0890

[`src/http/handlers/admin/customers_mutations.rs`](../../../src/http/handlers/admin/customers_mutations.rs)

- Handler, Karta · [66](../../../src/http/handlers/admin/customers_mutations.rs#L66), [90](../../../src/http/handlers/admin/customers_mutations.rs#L90) → [BR-CATALOG-003](../rules/catalog.md#br-catalog-003)

## SRC-0891

[`src/http/handlers/admin/customers_parts/item_group_tree.rs`](../../../src/http/handlers/admin/customers_parts/item_group_tree.rs)

- Karta · [1](../../../src/http/handlers/admin/customers_parts/item_group_tree.rs#L1) → [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)
- Handler · [1](../../../src/http/handlers/admin/customers_parts/item_group_tree.rs#L1) → [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## SRC-0892

[`src/http/handlers/admin/items.rs`](../../../src/http/handlers/admin/items.rs)

- Handler, Karta · [12](../../../src/http/handlers/admin/items.rs#L12), [59](../../../src/http/handlers/admin/items.rs#L59) → [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)
- Handler, Karta · [101](../../../src/http/handlers/admin/items.rs#L101) → [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)
- Karta · [123](../../../src/http/handlers/admin/items.rs#L123) → [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)
- Handler · [123](../../../src/http/handlers/admin/items.rs#L123) → [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)
- Karta · [165](../../../src/http/handlers/admin/items.rs#L165) → [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)
- Karta · [183](../../../src/http/handlers/admin/items.rs#L183) → [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## SRC-0893

[`src/http/handlers/admin/mod.rs`](../../../src/http/handlers/admin/mod.rs)

- Karta · [156](../../../src/http/handlers/admin/mod.rs#L156) → [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MATERIAL-009](../rules/material.md#br-material-009)

## SRC-0894

[`src/http/handlers/admin/pending_orders.rs`](../../../src/http/handlers/admin/pending_orders.rs)

- Handler, Karta · [26](../../../src/http/handlers/admin/pending_orders.rs#L26) → [BR-MAP-007](../rules/map.md#br-map-007)
- Handler · [55](../../../src/http/handlers/admin/pending_orders.rs#L55) → [BR-MAP-007](../rules/map.md#br-map-007)

## SRC-0895

[`src/http/handlers/admin/production_maps/astatka.rs`](../../../src/http/handlers/admin/production_maps/astatka.rs)

- Karta · [29](../../../src/http/handlers/admin/production_maps/astatka.rs#L29), [93](../../../src/http/handlers/admin/production_maps/astatka.rs#L93) → [BR-HISTORY-009](../rules/history.md#br-history-009)
- Handler · [29](../../../src/http/handlers/admin/production_maps/astatka.rs#L29) → [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-WASTE-005](../rules/waste.md#br-waste-005) · [BR-PAINT-001](../rules/paint.md#br-paint-001) · [BR-PAINT-002](../rules/paint.md#br-paint-002)
- Karta · [74](../../../src/http/handlers/admin/production_maps/astatka.rs#L74) → [BR-PAINT-001](../rules/paint.md#br-paint-001)
- Karta · [193](../../../src/http/handlers/admin/production_maps/astatka.rs#L193), [310](../../../src/http/handlers/admin/production_maps/astatka.rs#L310) → [BR-HISTORY-010](../rules/history.md#br-history-010)
- Handler · [193](../../../src/http/handlers/admin/production_maps/astatka.rs#L193) → [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-WASTE-005](../rules/waste.md#br-waste-005)
- Karta · [264](../../../src/http/handlers/admin/production_maps/astatka.rs#L264) → [BR-HISTORY-011](../rules/history.md#br-history-011)
- Karta · [340](../../../src/http/handlers/admin/production_maps/astatka.rs#L340), [347](../../../src/http/handlers/admin/production_maps/astatka.rs#L347), [374](../../../src/http/handlers/admin/production_maps/astatka.rs#L374) → [BR-REZKA-005](../rules/rezka.md#br-rezka-005)
- Handler · [340](../../../src/http/handlers/admin/production_maps/astatka.rs#L340) → [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-REZKA-006](../rules/rezka.md#br-rezka-006) · [BR-WASTE-005](../rules/waste.md#br-waste-005)

## SRC-0896

[`src/http/handlers/admin/production_maps/cancel_start.rs`](../../../src/http/handlers/admin/production_maps/cancel_start.rs)

- Karta · [12](../../../src/http/handlers/admin/production_maps/cancel_start.rs#L12) → [BR-CANCEL-001](../rules/cancel.md#br-cancel-001)
- Handler · [12](../../../src/http/handlers/admin/production_maps/cancel_start.rs#L12) → [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003)

## SRC-0897

[`src/http/handlers/admin/production_maps/completion.rs`](../../../src/http/handlers/admin/production_maps/completion.rs)

- Karta · [22](../../../src/http/handlers/admin/production_maps/completion.rs#L22) → [BR-SYNC-003](../rules/sync.md#br-sync-003)
- Handler · [22](../../../src/http/handlers/admin/production_maps/completion.rs#L22) → [BR-MACHINE-013](../rules/machine.md#br-machine-013) · [BR-SYNC-001](../rules/sync.md#br-sync-001) · [BR-SYNC-003](../rules/sync.md#br-sync-003) · [BR-SYNC-004](../rules/sync.md#br-sync-004) · [BR-SYNC-010](../rules/sync.md#br-sync-010)

## SRC-0898

[`src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs`](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs)

- Handler, Karta · [27](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L27) → [BR-HISTORY-012](../rules/history.md#br-history-012)
- Handler, Karta · [65](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L65) → [BR-CLOSE-005](../rules/close.md#br-close-005)
- Handler, Karta · [94](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L94), [160](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L160) → [BR-CLOSE-006](../rules/close.md#br-close-006)
- Karta · [191](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L191) → [BR-HISTORY-004](../rules/history.md#br-history-004)
- Handler · [191](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L191) → [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-HISTORY-012](../rules/history.md#br-history-012)

## SRC-0899

[`src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs`](../../../src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs)

- Karta · [48](../../../src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs#L48) → [BR-CANCEL-001](../rules/cancel.md#br-cancel-001)

## SRC-0900

[`src/http/handlers/admin/production_maps/helpers_parts/production_map_error.rs`](../../../src/http/handlers/admin/production_maps/helpers_parts/production_map_error.rs)

- Karta · [103](../../../src/http/handlers/admin/production_maps/helpers_parts/production_map_error.rs#L103) → [BR-MAP-017](../rules/map.md#br-map-017)

## SRC-0901

[`src/http/handlers/admin/production_maps/lamination_settings.rs`](../../../src/http/handlers/admin/production_maps/lamination_settings.rs)

- Handler, Karta · [11](../../../src/http/handlers/admin/production_maps/lamination_settings.rs#L11) → [BR-MACHINE-005](../rules/machine.md#br-machine-005)

## SRC-0902

[`src/http/handlers/admin/production_maps/layer_remainders.rs`](../../../src/http/handlers/admin/production_maps/layer_remainders.rs)

- Handler · [32](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L32) → [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-CALC-001](../rules/calc.md#br-calc-001)
- Handler · [113](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L113) → [BR-WIP-006](../rules/wip.md#br-wip-006)
- Karta · [139](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L139), [150](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L150), [172](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L172), [186](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L186) → [BR-WIP-006](../rules/wip.md#br-wip-006)

## SRC-0903

[`src/http/handlers/admin/production_maps/layer_roll_readings.rs`](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs)

- Handler · [4](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L4) → [BR-MATERIAL-008](../rules/material.md#br-material-008) · [BR-CALC-003](../rules/calc.md#br-calc-003)
- Karta · [21](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L21) → [BR-MATERIAL-008](../rules/material.md#br-material-008)
