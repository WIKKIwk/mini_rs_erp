SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '60s';

-- Older splits belong to the raw-material cutter system accounts. Keep their
-- original IDs while routing new preparation cuts to the worker identity table.
ALTER TABLE mini_raw_material_splits
    ADD COLUMN owner_role TEXT NOT NULL DEFAULT 'homashyo_rezkachi';

ALTER TABLE mini_raw_material_splits
    DROP CONSTRAINT mini_raw_material_splits_owner_ref_fkey,
    DROP CONSTRAINT mini_raw_material_splits_owner_ref_request_id_key,
    ADD COLUMN system_owner_ref TEXT GENERATED ALWAYS AS (
        CASE WHEN owner_role = 'homashyo_rezkachi' THEN owner_ref END
    ) STORED,
    ADD COLUMN worker_owner_ref TEXT GENERATED ALWAYS AS (
        CASE WHEN owner_role = 'tayyorlov_ishchisi' THEN owner_ref END
    ) STORED,
    ADD CONSTRAINT mini_raw_material_splits_owner_role_check
        CHECK (owner_role IN ('homashyo_rezkachi', 'tayyorlov_ishchisi')),
    ADD CONSTRAINT mini_raw_material_splits_system_owner_fkey
        FOREIGN KEY (system_owner_ref) REFERENCES mini_system_users(id) ON DELETE RESTRICT,
    ADD CONSTRAINT mini_raw_material_splits_worker_owner_fkey
        FOREIGN KEY (worker_owner_ref) REFERENCES mini_workers(id) ON DELETE RESTRICT,
    ADD CONSTRAINT mini_raw_material_splits_owner_request_key
        UNIQUE (owner_role, owner_ref, request_id),
    ADD CONSTRAINT mini_raw_material_splits_issue_owner_check
        CHECK (issue_id IS NULL OR owner_role = 'homashyo_rezkachi');

DROP INDEX mini_raw_material_splits_owner_history;
CREATE INDEX mini_raw_material_splits_owner_history
    ON mini_raw_material_splits(owner_role, owner_ref, created_at DESC);
