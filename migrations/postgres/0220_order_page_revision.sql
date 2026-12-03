-- Each transaction advances one stripe once. Readers take the sum in a single
-- MVCC snapshot. Transaction IDs select a stripe, never the order of commits.
CREATE TABLE mini_order_page_revision (
    bucket smallint PRIMARY KEY,
    ticks bigint NOT NULL DEFAULT 0,
    last_writer xid8,
    epoch uuid NOT NULL
);
INSERT INTO mini_order_page_revision(bucket, epoch)
SELECT bucket, seed FROM generate_series(0,31) AS bucket
CROSS JOIN (SELECT gen_random_uuid() AS seed) AS seed;
REVOKE ALL ON public.mini_order_page_revision FROM mini_rs_erp;
GRANT SELECT ON mini_order_page_revision TO mini_rs_erp;

CREATE FUNCTION mini_tick_order_page() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    writer xid8;
BEGIN
    IF TG_OP = 'UPDATE' THEN
        IF OLD IS NOT DISTINCT FROM NEW THEN RETURN NULL; END IF;
        IF TG_TABLE_NAME = 'mini_production_maps' THEN
            IF OLD.id LIKE 'template-%' AND NEW.id = OLD.id
               AND (to_jsonb(NEW) - 'lifecycle_changed_at') = (to_jsonb(OLD) - 'lifecycle_changed_at')
            THEN RETURN NULL; END IF;
        END IF;
    END IF;
    writer := pg_current_xact_id();
    UPDATE public.mini_order_page_revision SET ticks = ticks + 1, last_writer = writer
    WHERE bucket = mod(writer::text::numeric, 32)::integer AND last_writer IS DISTINCT FROM writer;
    IF FOUND AND TG_NARGS > 0 THEN
        PERFORM pg_notify('mini_production_live', 'state');
    END IF;
    RETURN NULL;
END $$;

-- Keep the ordinary live channel and its detailed queue events independent.
-- Include fields read by customer-name fallback and recently added WIP inputs.
DO $$
DECLARE target record;
BEGIN
    FOR target IN SELECT c.oid::regclass AS rel, c.relispartition,
        EXISTS (SELECT 1 FROM pg_trigger t WHERE t.tgrelid=c.oid
                AND t.tgname='mini_production_live_changed') AS has_live_trigger
        FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
        WHERE n.nspname='public' AND c.relkind IN ('r','p')
          AND c.relname ~ '^mini_(production_|queue_|order_|orders$|progress_|print_preflight_|opening_wip_|raw_material_|qolip_|paddon|active_rezka_|apparatus|canonical_apparatus_|training_|worker|customer|item|factory_location|inventory_|finished_goods_|pending_orders$|preparation_|layer_|bosma_|laminat|rezka_|completion_|quick_order_|scanned_wip_|material_link_|warehouse|gscale_|rps_|returned_paint_|waste_|calculate_material|combo_|system_users$)'
          AND c.relname NOT IN ('mini_order_page_revision','mini_queue_reorder_commands')
          AND c.relname NOT LIKE '%outbox'
    LOOP
        IF NOT target.relispartition THEN
            EXECUTE format('CREATE TRIGGER mini_order_page_change AFTER INSERT OR UPDATE OR DELETE ON %s FOR EACH ROW EXECUTE FUNCTION public.mini_tick_order_page(%s)',
                target.rel, CASE WHEN target.has_live_trigger THEN '' ELSE quote_literal('notify') END);
        END IF;
        EXECUTE format('CREATE TRIGGER mini_order_page_truncate AFTER TRUNCATE ON %s FOR EACH STATEMENT EXECUTE FUNCTION public.mini_tick_order_page(%s)',
            target.rel, CASE WHEN target.has_live_trigger THEN '' ELSE quote_literal('notify') END);
    END LOOP;
END $$;
REVOKE EXECUTE ON FUNCTION public.mini_tick_order_page() FROM PUBLIC, mini_rs_erp;
