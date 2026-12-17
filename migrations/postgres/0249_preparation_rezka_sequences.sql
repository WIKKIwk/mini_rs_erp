CREATE TABLE mini_preparation_rezka_sequences (
    owner_ref text NOT NULL REFERENCES mini_system_users(id) ON DELETE CASCADE,
    apparatus_id text NOT NULL,
    stock_ids text[] NOT NULL,
    last_move jsonb NOT NULL,
    PRIMARY KEY (owner_ref, apparatus_id)
);

GRANT SELECT, INSERT, UPDATE ON mini_preparation_rezka_sequences TO mini_rs_erp;
