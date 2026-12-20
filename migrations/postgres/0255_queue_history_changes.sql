-- Invalidate the complete affected order, including moves and backdated
-- corrections. Notifications and the audit tables retain their old contracts.
CREATE TABLE public.mini_queue_history_changes (
    writer xid8 NOT NULL DEFAULT pg_current_xact_id(),
    source text NOT NULL,
    order_id text
);
CREATE INDEX mini_queue_history_changes_writer ON public.mini_queue_history_changes(writer);
ALTER TABLE public.mini_queue_history_changes OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_queue_history_changes FROM PUBLIC, mini_rs_erp;
GRANT SELECT ON public.mini_queue_history_changes TO mini_rs_erp;

CREATE SEQUENCE public.mini_queue_history_sweep;
ALTER SEQUENCE public.mini_queue_history_sweep OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_queue_history_sweep FROM PUBLIC, mini_rs_erp;

CREATE FUNCTION public.mini_record_queue_history_change() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    cutoff xid8;
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        INSERT INTO public.mini_queue_history_changes(source) VALUES (TG_TABLE_NAME);
    ELSE
        IF TG_OP = 'DELETE' OR (TG_OP = 'UPDATE' AND OLD.order_id IS DISTINCT FROM NEW.order_id) THEN
            INSERT INTO public.mini_queue_history_changes(source, order_id) VALUES (TG_TABLE_NAME, OLD.order_id);
        END IF;
        IF TG_OP <> 'DELETE' THEN
            INSERT INTO public.mini_queue_history_changes(source, order_id) VALUES (TG_TABLE_NAME, NEW.order_id);
        END IF;
    END IF;
    -- Sequence order controls cleanup frequency only. Readers use MVCC visibility.
    IF nextval('public.mini_queue_history_sweep') % 256 = 0 THEN
        cutoff := public.mini_queue_snapshot_floor(pg_current_xact_id());
        DELETE FROM public.mini_queue_history_changes WHERE ctid IN (
            SELECT ctid FROM public.mini_queue_history_changes WHERE writer < cutoff
            FOR UPDATE SKIP LOCKED
        );
    END IF;
    RETURN NULL;
END $$;
ALTER FUNCTION public.mini_record_queue_history_change() OWNER TO mini_rs_erp_owner;
REVOKE EXECUTE ON FUNCTION public.mini_record_queue_history_change() FROM PUBLIC, mini_rs_erp;

CREATE TRIGGER mini_queue_event_change AFTER INSERT OR UPDATE OR DELETE
ON public.mini_queue_action_events FOR EACH ROW EXECUTE FUNCTION public.mini_record_queue_history_change();
CREATE TRIGGER mini_queue_event_reset AFTER TRUNCATE
ON public.mini_queue_action_events FOR EACH STATEMENT EXECUTE FUNCTION public.mini_record_queue_history_change();
CREATE TRIGGER mini_run_session_change AFTER INSERT OR UPDATE OR DELETE
ON public.mini_order_run_sessions FOR EACH ROW EXECUTE FUNCTION public.mini_record_queue_history_change();
CREATE TRIGGER mini_run_session_reset AFTER TRUNCATE
ON public.mini_order_run_sessions FOR EACH STATEMENT EXECUTE FUNCTION public.mini_record_queue_history_change();
