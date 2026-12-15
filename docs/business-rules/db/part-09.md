# SQL · DB-105 – DB-117

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-105

`mini_qolip_locations` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:532`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L532) `mini_qolip_locations` · [`PRIMARY KEY`:533](../../../migrations/postgres/0001_mini_erp_foundation.sql#L533) · [`CHECK`:550](../../../migrations/postgres/0001_mini_erp_foundation.sql#L550)
- **O‘zgarishlar va indekslar** [`0001`:1178](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1178) · [`0023`:2](../../../migrations/postgres/0023_qolip_13_rows.sql#L2) · [`0024`:1](../../../migrations/postgres/0024_qolip_legacy_lookup_index.sql#L1) · [`0029`:373](../../../migrations/postgres/0029_inventory_movements.sql#L373) · [`0165`:64](../../../migrations/postgres/0165_qolip_reworks.sql#L64) · [`0174`:52](../../../migrations/postgres/0174_qolip_storage_guards.sql#L52)
- **DELETE** [`save_checkout_tx`:153](../../../src/db/postgres_qolip/checkouts.rs#L153) · [`save_location`:63](../../../src/db/postgres_qolip/locations.rs#L63)
- **INSERT** [`reset_all_orders`:137](../../../src/db/postgres_order_reset_parts/part_01.rs#L137) · [`save_location`:74](../../../src/db/postgres_qolip/locations.rs#L74)
- **SELECT** [`inventory_asset_projection`:121](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L121) · [`delete_owned_material`:336](../../../src/db/postgres_preparation/materials.rs#L336) · [`delete_child_warehouse`:150](../../../src/db/postgres_preparation/warehouses.rs#L150) · [`validate_reacquired_qolip_checkouts_tx`:113](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L113) · [`validate_qolip_set_with_confirmation_tx`:281](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L281) · [`load`:40](../../../src/db/postgres_qolip/catalog_page.rs#L40) · [`save_checkout_tx`:118](../../../src/db/postgres_qolip/checkouts.rs#L118) · [`move_location_to_cell_in_transaction`:220](../../../src/db/postgres_qolip/locations.rs#L220) · [`send`:206](../../../src/db/postgres_qolip/reworks.rs#L206)
- **UPDATE** [`update_operational_item_projections`:309](../../../src/db/postgres_admin_catalog/helpers.rs#L309) · [`reserve_asset_tx`:123](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L123) · [`release_transfer_assets_tx`:187](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L187) · [`receive_transfer_assets_tx`:304](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L304) · [`save_checkout_tx`:143](../../../src/db/postgres_qolip/checkouts.rs#L143) · [`move_location_to_cell_in_transaction`:297](../../../src/db/postgres_qolip/locations.rs#L297)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) · [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-007](../rules/stock.md#br-stock-007) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## DB-106

`mini_qolip_mileage_contributions` · TABLE

- **Yaratish** [`migrations/postgres/0166_qolip_mileage.sql:21`](../../../migrations/postgres/0166_qolip_mileage.sql#L21) `mini_qolip_mileage_contributions` · [`CHECK`:22](../../../migrations/postgres/0166_qolip_mileage.sql#L22) · [`PRIMARY KEY`:30](../../../migrations/postgres/0166_qolip_mileage.sql#L30) · [`REFERENCES`:32](../../../migrations/postgres/0166_qolip_mileage.sql#L32)
- **O‘zgarishlar va indekslar** [`0166`:35](../../../migrations/postgres/0166_qolip_mileage.sql#L35)
- **INSERT** [`record_new_output_tx`:280](../../../src/db/postgres_qolip/mileage.rs#L280)
- **SELECT** [`correct_output_tx`:334](../../../src/db/postgres_qolip/mileage.rs#L334)
- **UPDATE** [`correct_output_tx`:368](../../../src/db/postgres_qolip/mileage.rs#L368)
- **Bog‘liq kartalar** [BR-QOLIP-014](../rules/qolip.md#br-qolip-014)

## DB-107

`mini_qolip_mileage_cycles` · TABLE

- **Yaratish** [`migrations/postgres/0166_qolip_mileage.sql:2`](../../../migrations/postgres/0166_qolip_mileage.sql#L2) `mini_qolip_mileage_cycles` · [`PRIMARY KEY`:3](../../../migrations/postgres/0166_qolip_mileage.sql#L3) · [`CHECK`:4](../../../migrations/postgres/0166_qolip_mileage.sql#L4) · [`UNIQUE`:11](../../../migrations/postgres/0166_qolip_mileage.sql#L11)
- **O‘zgarishlar va indekslar** [`0166`:14](../../../migrations/postgres/0166_qolip_mileage.sql#L14)
- **INSERT** [`begin_cycle_tx`:58](../../../src/db/postgres_qolip/mileage.rs#L58)
- **SELECT** [`begin_cycle_tx`:36](../../../src/db/postgres_qolip/mileage.rs#L36)
- **UPDATE** [`begin_cycle_tx`:49](../../../src/db/postgres_qolip/mileage.rs#L49)
- **Bog‘liq kartalar** [BR-QOLIP-014](../rules/qolip.md#br-qolip-014)

## DB-108

`mini_qolip_order_notes` · TABLE

- **Yaratish** [`migrations/postgres/0037_qolip_order_notes.sql:1`](../../../migrations/postgres/0037_qolip_order_notes.sql#L1) `mini_qolip_order_notes` · [`PRIMARY KEY`:12](../../../migrations/postgres/0037_qolip_order_notes.sql#L12) · [`CHECK`:13](../../../migrations/postgres/0037_qolip_order_notes.sql#L13)
- **O‘zgarishlar va indekslar** [`0037`:21](../../../migrations/postgres/0037_qolip_order_notes.sql#L21)
- **DELETE** [`reset_all_orders`:180](../../../src/db/postgres_order_reset_parts/part_01.rs#L180)
- **SELECT** [`reset_all_orders`:386](../../../src/db/postgres_order_reset_parts/part_01.rs#L386)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013)

## DB-109

`mini_qolip_paddon_events` · TABLE

- **Yaratish** [`migrations/postgres/0173_qolip_paddons.sql:37`](../../../migrations/postgres/0173_qolip_paddons.sql#L37) `mini_qolip_paddon_events` · [`PRIMARY KEY`:38](../../../migrations/postgres/0173_qolip_paddons.sql#L38) · [`REFERENCES`:38](../../../migrations/postgres/0173_qolip_paddons.sql#L38)
- **O‘zgarishlar va indekslar** [`0173`:42](../../../migrations/postgres/0173_qolip_paddons.sql#L42)
- **INSERT** [`event`:39](../../../src/db/postgres_qolip/paddons/actions.rs#L39)
- **Bog‘liq kartalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## DB-110

`mini_qolip_paddon_information` · TABLE

- **Yaratish** [`migrations/postgres/0216_qolip_paddon_information.sql:1`](../../../migrations/postgres/0216_qolip_paddon_information.sql#L1) `mini_qolip_paddon_information` · [`PRIMARY KEY`:2](../../../migrations/postgres/0216_qolip_paddon_information.sql#L2) · [`REFERENCES`:2](../../../migrations/postgres/0216_qolip_paddon_information.sql#L2) · [`CHECK`:3](../../../migrations/postgres/0216_qolip_paddon_information.sql#L3)
- **O‘zgarishlar va indekslar** [`0216`:15](../../../migrations/postgres/0216_qolip_paddon_information.sql#L15)
- **INSERT** [`save`:116](../../../src/db/postgres_qolip/product_information.rs#L116)
- **KEY** [`information_key`:28](../../../src/db/postgres_qolip/product_information.rs#L28)
- **UPDATE** [`save`:135](../../../src/db/postgres_qolip/product_information.rs#L135)
- **Bog‘liq kartalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## DB-111

`mini_qolip_paddon_members` · TABLE

- **Yaratish** [`migrations/postgres/0173_qolip_paddons.sql:12`](../../../migrations/postgres/0173_qolip_paddons.sql#L12) `mini_qolip_paddon_members` · [`PRIMARY KEY`:13](../../../migrations/postgres/0173_qolip_paddons.sql#L13) · [`REFERENCES`:14](../../../migrations/postgres/0173_qolip_paddons.sql#L14) · [`CHECK`:20](../../../migrations/postgres/0173_qolip_paddons.sql#L20)
- **O‘zgarishlar va indekslar** [`0173`:22](../../../migrations/postgres/0173_qolip_paddons.sql#L22)
- **INSERT** [`paddon_action`:165](../../../src/db/postgres_qolip/paddons/actions.rs#L165)
- **SELECT** [`paddon_action`:107](../../../src/db/postgres_qolip/paddons/actions.rs#L107)
- **UPDATE** [`paddon_action`:175](../../../src/db/postgres_qolip/paddons/actions.rs#L175)
- **Bog‘liq kartalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## DB-112

`mini_qolip_paddons` · TABLE

- **Yaratish** [`migrations/postgres/0173_qolip_paddons.sql:3`](../../../migrations/postgres/0173_qolip_paddons.sql#L3) `mini_qolip_paddons` · [`PRIMARY KEY`:4](../../../migrations/postgres/0173_qolip_paddons.sql#L4) · [`CHECK`:4](../../../migrations/postgres/0173_qolip_paddons.sql#L4)
- **O‘zgarishlar va indekslar** [`0173`:50](../../../migrations/postgres/0173_qolip_paddons.sql#L50) · [`0180`:2](../../../migrations/postgres/0180_qolip_paddon_delete.sql#L2)
- **INSERT** [`paddon_action`:89](../../../src/db/postgres_qolip/paddons/actions.rs#L89)
- **SELECT** [`paddon_action`:111](../../../src/db/postgres_qolip/paddons/actions.rs#L111)
- **UPDATE** [`paddon_action`:131](../../../src/db/postgres_qolip/paddons/actions.rs#L131)
- **Bog‘liq kartalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## DB-113

`mini_qolip_product_information` · TABLE

- **Yaratish** [`migrations/postgres/0207_qolip_product_information.sql:2`](../../../migrations/postgres/0207_qolip_product_information.sql#L2) `mini_qolip_product_information` · [`PRIMARY KEY`:3](../../../migrations/postgres/0207_qolip_product_information.sql#L3) · [`CHECK`:3](../../../migrations/postgres/0207_qolip_product_information.sql#L3)
- **O‘zgarishlar va indekslar** [`0207`:16](../../../migrations/postgres/0207_qolip_product_information.sql#L16)
- **INSERT** [`save`:116](../../../src/db/postgres_qolip/product_information.rs#L116)
- **KEY** [`information_key`:22](../../../src/db/postgres_qolip/product_information.rs#L22)
- **UPDATE** [`save`:135](../../../src/db/postgres_qolip/product_information.rs#L135)
- **Bog‘liq kartalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## DB-114

`mini_qolip_product_overrides` · TABLE

- **Yaratish** [`migrations/postgres/0148_qolip_product_overrides.sql:5`](../../../migrations/postgres/0148_qolip_product_overrides.sql#L5) `mini_qolip_product_overrides` · [`REFERENCES`:6](../../../migrations/postgres/0148_qolip_product_overrides.sql#L6) · [`CHECK`:10](../../../migrations/postgres/0148_qolip_product_overrides.sql#L10) · [`PRIMARY KEY`:15](../../../migrations/postgres/0148_qolip_product_overrides.sql#L15)
- **O‘zgarishlar va indekslar** [`0148`:17](../../../migrations/postgres/0148_qolip_product_overrides.sql#L17) · [`0165`:68](../../../migrations/postgres/0165_qolip_reworks.sql#L68) · [`0174`:58](../../../migrations/postgres/0174_qolip_storage_guards.sql#L58)
- **DELETE** [`transfer`:115](../../../src/db/postgres_qolip/product_transfer.rs#L115) · [`reuse`:147](../../../src/db/postgres_qolip/shared_sets.rs#L147)
- **Bog‘liq kartalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) · [BR-QOLIP-010](../rules/qolip.md#br-qolip-010)

## DB-115

`mini_qolip_product_specs` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:559`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L559) `mini_qolip_product_specs` · [`CHECK`:571](../../../migrations/postgres/0001_mini_erp_foundation.sql#L571)
- **O‘zgarishlar va indekslar** [`0001`:577](../../../migrations/postgres/0001_mini_erp_foundation.sql#L577) · [`0094`:56](../../../migrations/postgres/0094_qolip_warehouse_ownership.sql#L56) · [`0136`:9](../../../migrations/postgres/0136_qolip_alternative_sets.sql#L9) · [`0137`:20](../../../migrations/postgres/0137_qolip_set_integrity.sql#L20) · [`0147`:6](../../../migrations/postgres/0147_qolip_shared_sets.sql#L6) · [`0148`:2](../../../migrations/postgres/0148_qolip_product_overrides.sql#L2) · [`0154`:66](../../../migrations/postgres/0154_qolip_numeric_set_ids.sql#L66) · [`0155`:14](../../../migrations/postgres/0155_qolip_standalone_sets.sql#L14) · [`0165`:62](../../../migrations/postgres/0165_qolip_reworks.sql#L62) · [`0166`:62](../../../migrations/postgres/0166_qolip_mileage.sql#L62) · [`0174`:50](../../../migrations/postgres/0174_qolip_storage_guards.sql#L50)
- **INSERT** [`save_location`:48](../../../src/db/postgres_qolip/locations.rs#L48)
- **SELECT** [`rename_child_warehouse`:50](../../../src/db/postgres_preparation/warehouses.rs#L50) · [`require_order_qolips_available_tx`:56](../../../src/db/postgres_production_map/qolip/rework_availability.rs#L56) · [`validate_qolip_set_with_confirmation_tx`:272](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L272) · [`load`:41](../../../src/db/postgres_qolip/catalog_page.rs#L41) · [`save_checkout_tx`:90](../../../src/db/postgres_qolip/checkouts.rs#L90) · [`save_location`:54](../../../src/db/postgres_qolip/locations.rs#L54)
- **UPDATE** [`update_operational_item_projections`:314](../../../src/db/postgres_admin_catalog/helpers.rs#L314)
- **Bog‘liq kartalar** [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) · [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## DB-116

`mini_qolip_rework_requests` · TABLE

- **Yaratish** [`migrations/postgres/0165_qolip_reworks.sql:26`](../../../migrations/postgres/0165_qolip_reworks.sql#L26) `mini_qolip_rework_requests` · [`CHECK`:29](../../../migrations/postgres/0165_qolip_reworks.sql#L29) · [`PRIMARY KEY`:33](../../../migrations/postgres/0165_qolip_reworks.sql#L33)
- **O‘zgarishlar va indekslar** [`0165`:36](../../../migrations/postgres/0165_qolip_reworks.sql#L36)
- **SELECT** [`replay`:140](../../../src/db/postgres_qolip/reworks.rs#L140)
- **Bog‘liq kartalar** [BR-QOLIP-011](../rules/qolip.md#br-qolip-011)

## DB-117

`mini_qolip_reworks` · TABLE

- **Yaratish** [`migrations/postgres/0165_qolip_reworks.sql:2`](../../../migrations/postgres/0165_qolip_reworks.sql#L2) `mini_qolip_reworks` · [`PRIMARY KEY`:3](../../../migrations/postgres/0165_qolip_reworks.sql#L3) · [`CHECK`:3](../../../migrations/postgres/0165_qolip_reworks.sql#L3)
- **O‘zgarishlar va indekslar** [`0165`:21](../../../migrations/postgres/0165_qolip_reworks.sql#L21) · [`0174`:56](../../../migrations/postgres/0174_qolip_storage_guards.sql#L56)
- **INSERT** [`send`:222](../../../src/db/postgres_qolip/reworks.rs#L222)
- **SELECT** [`reject_qolip_in_use_tx`:196](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L196) · [`send`:198](../../../src/db/postgres_qolip/reworks.rs#L198)
- **UPDATE** [`receive`:295](../../../src/db/postgres_qolip/reworks.rs#L295)
- **Bog‘liq kartalar** [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011)
