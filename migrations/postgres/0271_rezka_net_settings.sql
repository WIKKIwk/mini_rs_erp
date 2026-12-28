CREATE TABLE mini_rezka_net_settings (
    singleton BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (singleton),
    strict BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_by_ref TEXT NOT NULL DEFAULT ''
);
INSERT INTO mini_rezka_net_settings (singleton) VALUES (TRUE);
GRANT SELECT, UPDATE ON mini_rezka_net_settings TO mini_rs_erp;
