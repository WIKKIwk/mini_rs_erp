-- The inventory listener already covers stock, assignments, placements and
-- warehouses. Publish the other inputs to the same commit-only channel.
DO $$
DECLARE target text;
BEGIN
    FOREACH target IN ARRAY ARRAY[
        'mini_preparation_split_starts', 'mini_raw_material_splits',
        'mini_preparation_team_memberships', 'mini_preparation_teams',
        'mini_preparation_worker_credentials', 'mini_workers',
        'mini_preparation_apparatus_settings', 'mini_preparation_cutting_jobs',
        'mini_gscale_receipts', 'mini_raw_material_paddons', 'mini_raw_material_paddon_units'
    ] LOOP
        EXECUTE format(
            'CREATE TRIGGER mini_rezka_live_changed AFTER INSERT OR UPDATE OR DELETE ON %I FOR EACH ROW EXECUTE FUNCTION mini_notify_inventory_live()',
            target);
        EXECUTE format(
            'CREATE TRIGGER mini_rezka_live_truncated AFTER TRUNCATE ON %I FOR EACH STATEMENT EXECUTE FUNCTION mini_notify_inventory_live()',
            target);
    END LOOP;
END;
$$;
