# SQL · DB-014 – DB-026

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-014

`mini_bosma_astatka_reports` · TABLE

- **Yaratish** [`migrations/postgres/0095_bosma_astatka_reports.sql:1`](../../../migrations/postgres/0095_bosma_astatka_reports.sql#L1) `mini_bosma_astatka_reports` · [`PRIMARY KEY`:2](../../../migrations/postgres/0095_bosma_astatka_reports.sql#L2) · [`REFERENCES`:3](../../../migrations/postgres/0095_bosma_astatka_reports.sql#L3) · [`CHECK`:6](../../../migrations/postgres/0095_bosma_astatka_reports.sql#L6)
- **O‘zgarishlar va indekslar** [`0095`:12](../../../migrations/postgres/0095_bosma_astatka_reports.sql#L12) · [`0146`:44](../../../migrations/postgres/0146_resume_pause_checkpoint.sql#L44)
- **INSERT** [`commit_report_tx`:186](../../../src/db/postgres_production_map/stage_execution.rs#L186)
- **Bog‘liq kartalar** [BR-HISTORY-009](../rules/history.md#br-history-009)

## DB-015

`mini_calculate_materials` · TABLE

- **Yaratish** [`migrations/postgres/0038_calculate_material_catalog.sql:1`](../../../migrations/postgres/0038_calculate_material_catalog.sql#L1) `mini_calculate_materials` · [`PRIMARY KEY`:2](../../../migrations/postgres/0038_calculate_material_catalog.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0038_calculate_material_catalog.sql#L3)
- **O‘zgarishlar va indekslar** [`0038`:8](../../../migrations/postgres/0038_calculate_material_catalog.sql#L8)
- **INSERT** [`save_on`:52](../../../src/db/postgres_calculate_material.rs#L52)
- **SELECT** [`formula_catalog_rows`:89](../../../src/db/postgres_preparation/formula_catalog.rs#L89)
- **Bog‘liq kartalar** [BR-CALC-006](../rules/calc.md#br-calc-006) · [BR-CALC-007](../rules/calc.md#br-calc-007) · [BR-FORMULA-001](../rules/formula.md#br-formula-001)

## DB-016

`mini_canonical_apparatus_change_outbox` · TABLE

- **Yaratish** [`migrations/postgres/0069_canonical_apparatus_revision_authority.sql:109`](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L109) `mini_canonical_apparatus_change_outbox` · [`PRIMARY KEY`:110](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L110) · [`REFERENCES`:119](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L119) · [`CHECK`:121](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L121) · [`UNIQUE`:127](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L127)
- **O‘zgarishlar va indekslar** [`0069`:260](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L260)
- **INSERT** [`insert_outbox`:336](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336)
- **Bog‘liq kartalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-008](../rules/machine.md#br-machine-008) · [BR-MACHINE-011](../rules/machine.md#br-machine-011)

## DB-017

`mini_canonical_apparatus_heads` · TABLE

- **Yaratish** [`migrations/postgres/0069_canonical_apparatus_revision_authority.sql:95`](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L95) `mini_canonical_apparatus_heads` · [`PRIMARY KEY`:96](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L96) · [`REFERENCES`:102](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L102)
- **O‘zgarishlar va indekslar** [`0069`:257](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L257)
- **INSERT** [`cas_head`:303](../../../src/db/postgres_canonical_apparatus/mutations.rs#L303)
- **UPDATE** [`cas_head`:289](../../../src/db/postgres_canonical_apparatus/mutations.rs#L289)
- **Bog‘liq kartalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007)

## DB-018

`mini_canonical_apparatus_identities` · TABLE

- **Yaratish** [`migrations/postgres/0069_canonical_apparatus_revision_authority.sql:6`](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L6) `mini_canonical_apparatus_identities` · [`PRIMARY KEY`:7](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L7) · [`UNIQUE`:8](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L8) · [`CHECK`:12](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L12)
- **O‘zgarishlar va indekslar** [`0069`:245](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L245)
- **INSERT** [`insert_identity`:217](../../../src/db/postgres_canonical_apparatus/mutations.rs#L217)
- **Bog‘liq kartalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007)

## DB-019

`mini_canonical_apparatus_revisions` · TABLE

- **Yaratish** [`migrations/postgres/0069_canonical_apparatus_revision_authority.sql:34`](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L34) `mini_canonical_apparatus_revisions` · [`PRIMARY KEY`:53](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L53) · [`REFERENCES`:56](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L56) · [`CHECK`:58](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L58) · [`UNIQUE`:89](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L89)
- **O‘zgarishlar va indekslar** [`0069`:251](../../../migrations/postgres/0069_canonical_apparatus_revision_authority.sql#L251)
- **INSERT** [`insert_revision`:245](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245)
- **Bog‘liq kartalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-008](../rules/machine.md#br-machine-008) · [BR-MACHINE-011](../rules/machine.md#br-machine-011)

## DB-020

`mini_combo_masters` · TABLE

- **Yaratish** [`migrations/postgres/0169_combo_catalog.sql:27`](../../../migrations/postgres/0169_combo_catalog.sql#L27) `mini_combo_masters` · [`PRIMARY KEY`:28](../../../migrations/postgres/0169_combo_catalog.sql#L28) · [`CHECK`:28](../../../migrations/postgres/0169_combo_catalog.sql#L28) · [`REFERENCES`:29](../../../migrations/postgres/0169_combo_catalog.sql#L29) · [`UNIQUE`:33](../../../migrations/postgres/0169_combo_catalog.sql#L33)
- **O‘zgarishlar va indekslar** [`0169`:60](../../../migrations/postgres/0169_combo_catalog.sql#L60)
- **INSERT** [`save`:110](../../../src/db/postgres_combo.rs#L110)
- **SELECT** [`save`:63](../../../src/db/postgres_combo.rs#L63)
- **Bog‘liq kartalar** [BR-PLAN-006](../rules/plan.md#br-plan-006)

## DB-021

`mini_combo_revisions` · TABLE

- **Yaratish** [`migrations/postgres/0169_combo_catalog.sql:35`](../../../migrations/postgres/0169_combo_catalog.sql#L35) `mini_combo_revisions` · [`REFERENCES`:36](../../../migrations/postgres/0169_combo_catalog.sql#L36) · [`CHECK`:37](../../../migrations/postgres/0169_combo_catalog.sql#L37) · [`UNIQUE`:38](../../../migrations/postgres/0169_combo_catalog.sql#L38) · [`PRIMARY KEY`:43](../../../migrations/postgres/0169_combo_catalog.sql#L43)
- **O‘zgarishlar va indekslar** [`0169`:58](../../../migrations/postgres/0169_combo_catalog.sql#L58)
- **INSERT** [`revision`:55](../../../src/db/postgres_combo/writes.rs#L55)
- **SELECT** [`save`:87](../../../src/db/postgres_combo.rs#L87) · [`get_tx`:171](../../../src/db/postgres_combo.rs#L171) · [`reject_combo_sku`:18](../../../src/db/postgres_combo/validation.rs#L18)
- **Bog‘liq kartalar** [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-PLAN-007](../rules/plan.md#br-plan-007) · [BR-PLAN-008](../rules/plan.md#br-plan-008)

## DB-022

`mini_customer_items` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:130`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L130) `mini_customer_items` · [`REFERENCES`:131](../../../migrations/postgres/0001_mini_erp_foundation.sql#L131) · [`PRIMARY KEY`:134](../../../migrations/postgres/0001_mini_erp_foundation.sql#L134) · [`CHECK`:135](../../../migrations/postgres/0001_mini_erp_foundation.sql#L135)
- **O‘zgarishlar va indekslar** [`0002`:4](../../../migrations/postgres/0002_order_integrity.sql#L4) · [`0015`:4](../../../migrations/postgres/0015_item_identity_updates.sql#L4) · [`0169`:175](../../../migrations/postgres/0169_combo_catalog.sql#L175)
- **DELETE** [`unassign_customer_item_guarded`:256](../../../src/db/postgres_customer.rs#L256)
- **INSERT** [`insert_item_with_customer`:115](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L115) · [`revision`:68](../../../src/db/postgres_combo/writes.rs#L68) · [`assign_customer_item`:179](../../../src/db/postgres_customer.rs#L179)
- **SELECT** [`customerless_items_in_subtree`:127](../../../src/db/postgres_admin_catalog/customer_policy.rs#L127) · [`items_page_in_groups`:208](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L208) · [`components`:73](../../../src/db/postgres_combo/validation.rs#L73) · [`unassign_customer_item_guarded`:225](../../../src/db/postgres_customer.rs#L225) · [`delete_owned_material`:335](../../../src/db/postgres_preparation/materials.rs#L335) · [`load`:86](../../../src/db/postgres_qolip/catalog_page.rs#L86)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) · [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## DB-023

`mini_customers` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:119`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L119) `mini_customers` · [`PRIMARY KEY`:120](../../../migrations/postgres/0001_mini_erp_foundation.sql#L120) · [`CHECK`:126](../../../migrations/postgres/0001_mini_erp_foundation.sql#L126)
- **O‘zgarishlar va indekslar** [`0003`:137](../../../migrations/postgres/0003_erp_data_integrity.sql#L137)
- **INSERT** [`create_customer`:101](../../../src/db/postgres_customer.rs#L101)
- **SELECT** [`insert_item_with_customer`:66](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L66) · [`items_page_in_groups`:209](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L209) · [`components`:37](../../../src/db/postgres_combo/validation.rs#L37) · [`load`:87](../../../src/db/postgres_qolip/catalog_page.rs#L87)
- **Bog‘liq kartalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) · [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)

## DB-024

`mini_engine_events` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:966`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L966) `mini_engine_events` · [`PRIMARY KEY`:967](../../../migrations/postgres/0001_mini_erp_foundation.sql#L967) · [`CHECK`:976](../../../migrations/postgres/0001_mini_erp_foundation.sql#L976) · [`UNIQUE`:979](../../../migrations/postgres/0001_mini_erp_foundation.sql#L979)
- **O‘zgarishlar va indekslar** [`0001`:1218](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1218)
- **DELETE** [`reset_all_orders`:340](../../../src/db/postgres_order_reset_parts/part_01.rs#L340)
- **INSERT** [`update`:37](../../../src/db/postgres_production_map/qolip_start_settings.rs#L37) · [`transfer`:126](../../../src/db/postgres_qolip/product_transfer.rs#L126) · [`reuse`:153](../../../src/db/postgres_qolip/shared_sets.rs#L153)
- **SELECT** [`reset_all_orders`:400](../../../src/db/postgres_order_reset_parts/part_01.rs#L400) · [`transfer`:23](../../../src/db/postgres_qolip/product_transfer.rs#L23)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) · [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) · [BR-QOLIP-010](../rules/qolip.md#br-qolip-010)

## DB-025

`mini_factory_location_apparatus_links` · TABLE

- **Yaratish** [`migrations/postgres/0028_factory_locations.sql:35`](../../../migrations/postgres/0028_factory_locations.sql#L35) `mini_factory_location_apparatus_links` · [`REFERENCES`:37](../../../migrations/postgres/0028_factory_locations.sql#L37) · [`PRIMARY KEY`:41](../../../migrations/postgres/0028_factory_locations.sql#L41)
- **O‘zgarishlar va indekslar** [`0028`:44](../../../migrations/postgres/0028_factory_locations.sql#L44) · [`0065`:267](../../../migrations/postgres/0065_canonical_apparatus_cutover.sql#L267)
- **DELETE** [`replace_apparatus`:114](../../../src/db/postgres_factory_location.rs#L114)
- **Bog‘liq kartalar** [BR-MACHINE-010](../rules/machine.md#br-machine-010)

## DB-026

`mini_factory_locations` · TABLE

- **Yaratish** [`migrations/postgres/0028_factory_locations.sql:22`](../../../migrations/postgres/0028_factory_locations.sql#L22) `mini_factory_locations` · [`PRIMARY KEY`:23](../../../migrations/postgres/0028_factory_locations.sql#L23) · [`CHECK`:28](../../../migrations/postgres/0028_factory_locations.sql#L28)
- **O‘zgarishlar va indekslar** [`0028`:32](../../../migrations/postgres/0028_factory_locations.sql#L32) · [`0029`:124](../../../migrations/postgres/0029_inventory_movements.sql#L124)
- **UPDATE** [`replace_apparatus`:101](../../../src/db/postgres_factory_location.rs#L101)
- **Bog‘liq kartalar** [BR-MACHINE-010](../rules/machine.md#br-machine-010)
