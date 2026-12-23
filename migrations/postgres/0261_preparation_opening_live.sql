-- 0259 already journals orders, layers, jobs, receipts and stock. Record
-- the remaining dependencies of Opening WIP in the same transaction log.
CREATE FUNCTION mini_track_preparation_opening() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    INSERT INTO public.mini_preparation_order_changes(writer,kind,ref)
        VALUES (pg_current_xact_id(),'opening',TG_TABLE_NAME) ON CONFLICT DO NOTHING;
    PERFORM pg_notify('mini_preparation_orders_live','opening');
    RETURN NULL;
END $$;

DO $$
DECLARE t text;
BEGIN
    FOREACH t IN ARRAY ARRAY[
        'mini_preparation_apparatus_settings','mini_preparation_material_responsibilities',
        'mini_warehouses','mini_warehouse_assignments','mini_raw_material_assignments',
        'mini_inventory_placements','mini_inventory_locations'
    ] LOOP
        EXECUTE format('CREATE TRIGGER mini_opening_track AFTER INSERT OR DELETE OR UPDATE OR TRUNCATE ON %I
            FOR EACH STATEMENT EXECUTE FUNCTION mini_track_preparation_opening()', t);
    END LOOP;
END $$;

-- The order tracker skips display-only edits. These columns appear on the picker.
CREATE TRIGGER mini_opening_map AFTER UPDATE OF title,code,order_number ON mini_production_maps
    FOR EACH ROW WHEN ((OLD.title,OLD.code,OLD.order_number) IS DISTINCT FROM
                       (NEW.title,NEW.code,NEW.order_number))
    EXECUTE FUNCTION mini_track_preparation_opening();

-- A movement can revoke cancellation even if no stock quantity changed.
CREATE TRIGGER mini_opening_movement AFTER INSERT OR UPDATE OR DELETE ON mini_raw_material_events
    FOR EACH STATEMENT EXECUTE FUNCTION mini_track_preparation_opening();
