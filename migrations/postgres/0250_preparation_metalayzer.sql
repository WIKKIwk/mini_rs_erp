ALTER TABLE mini_preparation_team_memberships
    DROP CONSTRAINT mini_preparation_team_memberships_apparatus_check,
    DROP CONSTRAINT preparation_rezka_machine_stage,
    ADD CONSTRAINT mini_preparation_team_memberships_apparatus_check
        CHECK (apparatus IN ('preparation', 'large', 'small', 'metalayzer')),
    ADD CONSTRAINT preparation_rezka_machine_stage CHECK (
        (rezka_machine_id IS NULL AND apparatus IS DISTINCT FROM 'metalayzer') OR
        (rezka_machine_id IS NOT NULL AND btrim(rezka_machine_id) <> ''
         AND apparatus IS NOT NULL AND apparatus IN ('large', 'small', 'metalayzer'))
    );
