-- Checkpoints only exist for original starts, never for a continuation.
ALTER TABLE mini_preparation_split_starts ADD COLUMN cancel_checkpoint jsonb;
ALTER TABLE mini_preparation_cutting_jobs ADD COLUMN cancel_checkpoint jsonb;
CREATE TABLE mini_preparation_work_corrections (
    token text PRIMARY KEY CHECK (length(token)=64),
    worker_id text NOT NULL REFERENCES mini_workers(id),
    target jsonb NOT NULL,
    split_id text UNIQUE REFERENCES mini_raw_material_splits(id),
    created_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE TRIGGER mini_work_correction_immutable BEFORE UPDATE OR DELETE ON mini_preparation_work_corrections
    FOR EACH ROW EXECUTE FUNCTION mini_raw_material_events_block_mutation();
GRANT SELECT,INSERT ON mini_preparation_work_corrections TO mini_rs_erp;

-- Keep every original split and QR in the ledger. Only the outstanding final
-- cut owns the parent. Moving the unique key avoids editing immutable reports.
CREATE TABLE mini_split_final_claims (
    parent_stock_id text PRIMARY KEY REFERENCES mini_raw_material_stock(id),
    split_id text UNIQUE NOT NULL REFERENCES mini_raw_material_splits(id)
);
INSERT INTO mini_split_final_claims SELECT parent_stock_id,id FROM mini_raw_material_splits WHERE NOT is_partial;
DROP INDEX mini_split_final_parent;
CREATE FUNCTION mini_claim_split_parent() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NOT NEW.is_partial THEN
        INSERT INTO mini_split_final_claims VALUES(NEW.parent_stock_id,NEW.id);
    END IF;
    RETURN NULL;
END $$;
CREATE TRIGGER mini_claim_split_parent AFTER INSERT ON mini_raw_material_splits
    FOR EACH ROW EXECUTE FUNCTION mini_claim_split_parent();
CREATE OR REPLACE FUNCTION mini_raw_material_split_parent_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM mini_split_final_claims WHERE parent_stock_id=OLD.id)
       AND (NEW.qty <> 0 OR NEW.status <> 'consumed' OR NEW.barcode <> OLD.barcode) THEN
        RAISE EXCEPTION 'raw_material_split_parent_consumed';
    END IF;
    RETURN NEW;
END $$;
GRANT SELECT,INSERT,DELETE ON mini_split_final_claims TO mini_rs_erp;
CREATE VIEW mini_current_raw_material_splits AS SELECT s.* FROM mini_raw_material_splits s
    WHERE NOT EXISTS (SELECT 1 FROM mini_preparation_work_corrections c WHERE c.split_id=s.id);
GRANT SELECT ON mini_current_raw_material_splits TO mini_rs_erp;
