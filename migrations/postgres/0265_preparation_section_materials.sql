-- Keep the old manual links for audit only. The live projection drives order
-- eligibility, cutting, formula and stock checks and their existing triggers.
ALTER TABLE mini_preparation_material_responsibilities
    ADD COLUMN section_id text REFERENCES mini_production_sections(id);

CREATE TABLE mini_preparation_legacy_material_assignments AS
    SELECT principal_role, principal_ref, material_id, material_name, created_at
    FROM mini_preparation_material_responsibilities WHERE NOT section_managed;

INSERT INTO mini_preparation_material_responsibilities
    (principal_role,principal_ref,material_id,material_name,section_managed,section_id)
SELECT 'tayyorlov_masteri', m.master_id, c.key, c.value, true, s.id
FROM mini_production_sections s
CROSS JOIN LATERAL jsonb_array_elements_text(s.masters) m(master_id)
CROSS JOIN LATERAL jsonb_each_text(s.materials) c
WHERE NOT s.archived
ON CONFLICT (principal_role,principal_ref,material_id) DO UPDATE
    SET material_name=excluded.material_name, section_managed=true, section_id=excluded.section_id;

DELETE FROM mini_preparation_material_responsibilities WHERE section_id IS NULL;
ALTER TABLE mini_preparation_material_responsibilities
    ALTER COLUMN section_id SET NOT NULL,
    DROP COLUMN section_managed;
CREATE INDEX mini_preparation_responsibility_section ON mini_preparation_material_responsibilities(section_id);

-- Project a section in the same transaction, including removal or archival.
-- The primary key rejects an overlapping master/material in a second section.
CREATE FUNCTION mini_sync_preparation_section_materials() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM mini_preparation_material_responsibilities r
    WHERE r.section_id=NEW.id AND
        (NEW.archived OR NOT (NEW.masters ? r.principal_ref AND NEW.materials ? r.material_id));
    IF NOT NEW.archived THEN
        INSERT INTO mini_preparation_material_responsibilities AS r
            (principal_role,principal_ref,material_id,material_name,section_id)
        SELECT 'tayyorlov_masteri', m.master_id, c.key, c.value, NEW.id
        FROM jsonb_array_elements_text(NEW.masters) m(master_id)
        CROSS JOIN jsonb_each_text(NEW.materials) c
        WHERE NOT EXISTS (
            SELECT 1 FROM mini_preparation_material_responsibilities existing
            WHERE existing.section_id=NEW.id AND existing.principal_ref=m.master_id
              AND existing.material_id=c.key
        );
        UPDATE mini_preparation_material_responsibilities r
        SET material_name=NEW.materials->>r.material_id
        WHERE r.section_id=NEW.id AND r.material_name IS DISTINCT FROM NEW.materials->>r.material_id;
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER mini_project_section_materials
AFTER INSERT OR UPDATE OF masters,materials,archived ON mini_production_sections
FOR EACH ROW EXECUTE FUNCTION mini_sync_preparation_section_materials();
