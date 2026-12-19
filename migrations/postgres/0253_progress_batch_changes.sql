-- Invalidate whole order histories. A changed batch can affect the route,
-- availability and relative position of other rolls belonging to that order.
CREATE TABLE public.mini_progress_batch_changes (
    writer xid8 NOT NULL DEFAULT pg_current_xact_id(),
    order_id text
);
CREATE INDEX mini_progress_batch_changes_writer ON public.mini_progress_batch_changes(writer);
ALTER TABLE public.mini_progress_batch_changes OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_progress_batch_changes FROM PUBLIC, mini_rs_erp;
GRANT SELECT ON public.mini_progress_batch_changes TO mini_rs_erp;

-- Independent housekeeping counter. Only transaction visibility is a cursor.
CREATE SEQUENCE public.mini_progress_batch_sweep;
ALTER SEQUENCE public.mini_progress_batch_sweep OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_progress_batch_sweep FROM PUBLIC, mini_rs_erp;

CREATE FUNCTION public.mini_record_progress_batch_change() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    cutoff xid8;
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        INSERT INTO public.mini_progress_batch_changes DEFAULT VALUES;
    ELSE
        IF TG_OP = 'DELETE' OR (TG_OP = 'UPDATE' AND OLD.order_id IS DISTINCT FROM NEW.order_id) THEN
            INSERT INTO public.mini_progress_batch_changes(order_id) VALUES (OLD.order_id);
        END IF;
        IF TG_OP <> 'DELETE' THEN
            INSERT INTO public.mini_progress_batch_changes(order_id) VALUES (NEW.order_id);
        END IF;
    END IF;
    IF nextval('public.mini_progress_batch_sweep') % 256 = 0 THEN
        cutoff := public.mini_queue_snapshot_floor(pg_current_xact_id());
        DELETE FROM public.mini_progress_batch_changes WHERE ctid IN (
            SELECT ctid FROM public.mini_progress_batch_changes WHERE writer < cutoff
            FOR UPDATE SKIP LOCKED
        );
    END IF;
    RETURN NULL;
END $$;
ALTER FUNCTION public.mini_record_progress_batch_change() OWNER TO mini_rs_erp_owner;
REVOKE EXECUTE ON FUNCTION public.mini_record_progress_batch_change() FROM PUBLIC, mini_rs_erp;

CREATE TRIGGER mini_batch_history_change AFTER INSERT OR UPDATE OR DELETE
ON public.mini_progress_batches FOR EACH ROW EXECUTE FUNCTION public.mini_record_progress_batch_change();
CREATE TRIGGER mini_batch_history_reset AFTER TRUNCATE ON public.mini_progress_batches
FOR EACH STATEMENT EXECUTE FUNCTION public.mini_record_progress_batch_change();
