CREATE TABLE mini_preparation_apparatus_settings (
    owner_ref TEXT PRIMARY KEY REFERENCES mini_system_users(id) ON DELETE CASCADE,
    settings_json JSONB NOT NULL CHECK (jsonb_typeof(settings_json) = 'object')
);

GRANT SELECT, INSERT, UPDATE ON mini_preparation_apparatus_settings TO mini_rs_erp;
