-- Keep inventory consumers on their existing channel. Separate unrelated
-- commits for worker queues; never include raw identifiers or row data.
CREATE OR REPLACE FUNCTION mini_notify_inventory_live()
RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE topic text := 'inventory';
BEGIN
    IF TG_OP = 'UPDATE' AND OLD IS NOT DISTINCT FROM NEW THEN
        RETURN NULL;
    END IF;
    IF TG_TABLE_NAME IN ('mini_warehouses','mini_warehouse_assignments',
        'mini_preparation_team_memberships','mini_preparation_teams',
        'mini_preparation_worker_credentials','mini_workers','mini_preparation_apparatus_settings',
        'mini_auth_accounts','mini_auth_builtin_identities','mini_apparatus') THEN
        topic := 'state';
    ELSIF TG_TABLE_NAME = 'mini_raw_material_stock' AND TG_OP <> 'TRUNCATE' THEN
        IF TG_OP <> 'INSERT' THEN
            PERFORM pg_notify('mini_inventory_live', 'stock:' ||
                encode(sha256(convert_to(lower(coalesce(OLD.warehouse,'')),'UTF8')), 'hex'));
        END IF;
        IF TG_OP <> 'DELETE' THEN
            PERFORM pg_notify('mini_inventory_live', 'stock:' ||
                encode(sha256(convert_to(lower(coalesce(NEW.warehouse,'')),'UTF8')), 'hex'));
        END IF;
        RETURN NULL;
    ELSIF TG_TABLE_NAME IN ('mini_raw_material_stock','mini_inventory_locations',
        'mini_inventory_placements','mini_raw_material_assignments','mini_preparation_split_starts',
        'mini_raw_material_splits','mini_preparation_cutting_jobs','mini_gscale_receipts',
        'mini_raw_material_paddons','mini_raw_material_paddon_units') THEN
        topic := 'split';
    END IF;
    PERFORM pg_notify('mini_inventory_live', topic);
    RETURN NULL;
END;
$$;
