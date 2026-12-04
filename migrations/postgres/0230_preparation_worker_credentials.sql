CREATE TABLE mini_preparation_worker_credentials (
    worker_id TEXT PRIMARY KEY REFERENCES mini_workers(id) ON DELETE CASCADE,
    phone TEXT NOT NULL UNIQUE,
    credential_hash TEXT
);

GRANT SELECT, INSERT, UPDATE ON mini_preparation_worker_credentials TO mini_rs_erp;
