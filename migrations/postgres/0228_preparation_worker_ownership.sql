ALTER TABLE mini_workers
    ADD COLUMN preparation_owner_ref TEXT REFERENCES mini_system_users(id) ON DELETE SET NULL;

CREATE INDEX mini_workers_active_preparation_owner
    ON mini_workers (preparation_owner_ref)
    WHERE active AND preparation_owner_ref IS NOT NULL;
