ALTER TABLE mini_system_users DROP CONSTRAINT mini_system_users_role_allowed;
ALTER TABLE mini_system_users ADD CONSTRAINT mini_system_users_role_allowed
    CHECK (role IN ('qolipchi', 'boyoqchi', 'tayyorlov_masteri', 'homashyo_rezkachi',
        'sales_manager', 'brigader', 'rezka_master', 'metalayzer', 'chiqindi_qabulchi', 'director', 'hr', 'otk'));

-- Keep the original label readable even after a map is edited or removed.
CREATE TABLE mini_otk_samples (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    order_id text NOT NULL CHECK (btrim(order_id) <> ''),
    actor_ref text NOT NULL CHECK (btrim(actor_ref) <> ''),
    request_id text NOT NULL CHECK (btrim(request_id) <> ''),
    snapshot jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    UNIQUE (actor_ref, request_id)
);
CREATE INDEX mini_otk_samples_order ON mini_otk_samples(order_id, id DESC);
GRANT SELECT, INSERT ON mini_otk_samples TO mini_rs_erp;
GRANT USAGE ON SEQUENCE mini_otk_samples_id_seq TO mini_rs_erp;
