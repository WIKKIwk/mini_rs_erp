-- A null binding keeps existing workers on the first machine of their stage.
ALTER TABLE mini_preparation_team_memberships
    ADD COLUMN rezka_machine_id text,
    ADD CONSTRAINT preparation_rezka_machine_stage CHECK (
        rezka_machine_id IS NULL OR
        (apparatus IS NOT NULL AND apparatus IN ('large', 'small') AND btrim(rezka_machine_id) <> '')
    );
