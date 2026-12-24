ALTER TABLE mini_system_users DROP CONSTRAINT mini_system_users_role_allowed;
ALTER TABLE mini_system_users ADD CONSTRAINT mini_system_users_role_allowed
    CHECK (role IN ('qolipchi', 'boyoqchi', 'tayyorlov_masteri', 'homashyo_rezkachi',
        'sales_manager', 'brigader', 'rezka_master', 'metalayzer', 'chiqindi_qabulchi', 'director', 'hr'));

CREATE TABLE mini_people_cards (
    role text NOT NULL, person_id text NOT NULL, data jsonb NOT NULL,
    editor text NOT NULL, revision bigint NOT NULL DEFAULT 1,
    updated_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(role,person_id)
);
CREATE TABLE mini_people_attendance (
    role text NOT NULL, person_id text NOT NULL, work_date date NOT NULL,
    present boolean NOT NULL, editor text NOT NULL, updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY(role,person_id,work_date)
);
CREATE TABLE mini_people_incidents (
    id text PRIMARY KEY, occurred_at timestamptz NOT NULL, area text NOT NULL,
    place text NOT NULL, description text NOT NULL, action text NOT NULL,
    editor text NOT NULL, created_at timestamptz NOT NULL DEFAULT now()
);
GRANT SELECT, INSERT, UPDATE ON mini_people_cards,mini_people_attendance TO mini_rs_erp;
GRANT SELECT, INSERT ON mini_people_incidents TO mini_rs_erp;
