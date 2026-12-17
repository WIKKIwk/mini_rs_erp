ALTER TABLE mini_preparation_split_starts ADD COLUMN paused boolean NOT NULL DEFAULT false;
ALTER TABLE mini_raw_material_splits
    ADD COLUMN is_partial boolean NOT NULL DEFAULT false,
    DROP CONSTRAINT mini_raw_material_splits_parent_stock_id_key,
    ADD CONSTRAINT mini_split_partial_balance CHECK (NOT is_partial OR (
        owner_role='tayyorlov_ishchisi' AND waste_kg=0 AND issue_id IS NULL
        AND response_json ?& ARRAY['remaining_kg','remaining_length_m']
        AND (response_json->>'remaining_kg')::numeric > 0
        AND (response_json->>'remaining_length_m')::numeric > 0));
CREATE UNIQUE INDEX mini_split_final_parent ON mini_raw_material_splits(parent_stock_id) WHERE NOT is_partial;
CREATE INDEX mini_split_parent_cycles ON mini_raw_material_splits(parent_stock_id,created_at);
ALTER TABLE mini_raw_material_split_outputs ADD COLUMN diameter_mm numeric(18,6) CHECK (diameter_mm > 0);

CREATE OR REPLACE FUNCTION mini_raw_material_split_parent_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM mini_raw_material_splits WHERE parent_stock_id=OLD.id AND NOT is_partial)
       AND (NEW.qty <> 0 OR NEW.status <> 'consumed' OR NEW.barcode <> OLD.barcode) THEN
        RAISE EXCEPTION 'raw_material_split_parent_consumed';
    END IF;
    RETURN NEW;
END $$;
ALTER TABLE mini_raw_material_events
    DROP CONSTRAINT mini_rme_split_consistent,
    ADD CONSTRAINT mini_rme_split_consistent CHECK (
        (event_type NOT IN ('split_consumed','split_produced') AND source_type <> 'raw_material_split')
        OR (source_type = 'raw_material_split' AND order_id IS NULL AND apparatus IS NULL AND (
            (event_type = 'split_consumed' AND stock_status_before = 'available' AND stock_status_after = 'consumed')
            OR (event_type = 'split_consumed' AND stock_status_before = 'available'
                AND stock_status_after = 'available' AND payload_json @> '{"partial":true}'::jsonb)
            OR (event_type = 'split_produced' AND stock_status_before IS NULL AND stock_status_after = 'available')
            OR (event_type = 'split_consumed' AND payload_json->>'source' IS NOT DISTINCT FROM 'raw_material_paddon'
                AND stock_status_before = 'on_paddon' AND stock_status_after = 'on_paddon'))));
