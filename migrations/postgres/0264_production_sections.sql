CREATE TABLE mini_production_sections (
    id text PRIMARY KEY DEFAULT gen_random_uuid()::text,
    name text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 100),
    masters jsonb NOT NULL CHECK (jsonb_typeof(masters) = 'array'),
    materials jsonb NOT NULL CHECK (jsonb_typeof(materials) = 'object'),
    locked boolean NOT NULL DEFAULT false,
    archived boolean NOT NULL DEFAULT false,
    revision bigint NOT NULL DEFAULT 1,
    editor text NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE UNIQUE INDEX mini_active_section_names ON mini_production_sections(lower(name)) WHERE NOT archived;
CREATE TABLE mini_production_section_history (
    section_id text NOT NULL REFERENCES mini_production_sections(id),
    revision bigint NOT NULL,
    changed_at timestamptz NOT NULL,
    snapshot jsonb NOT NULL,
    PRIMARY KEY (section_id, revision)
);
ALTER TABLE mini_preparation_material_responsibilities
    ADD COLUMN section_managed boolean NOT NULL DEFAULT false;
GRANT SELECT, INSERT, UPDATE ON mini_production_sections TO mini_rs_erp;
GRANT SELECT, INSERT ON mini_production_section_history TO mini_rs_erp;
GRANT UPDATE ON mini_preparation_material_responsibilities TO mini_rs_erp;
