-- Only queue identities are journalled. Existing mini_production_live
-- notifications still wake readers and carry no additional application data.
CREATE TABLE public.mini_queue_snapshot_keys (
    writer xid8 NOT NULL DEFAULT pg_current_xact_id(),
    apparatus text,
    order_id text
);
CREATE INDEX mini_queue_snapshot_keys_writer ON public.mini_queue_snapshot_keys(writer);
ALTER TABLE public.mini_queue_snapshot_keys OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_queue_snapshot_keys FROM PUBLIC, mini_rs_erp;
GRANT SELECT ON public.mini_queue_snapshot_keys TO mini_rs_erp;

-- A sequence spaces out housekeeping only. Sequence allocation order is NOT
-- commit order. Readers and pruning use the same transaction visibility floor.
CREATE SEQUENCE public.mini_queue_snapshot_sweep;
ALTER SEQUENCE public.mini_queue_snapshot_sweep OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_queue_snapshot_sweep FROM PUBLIC, mini_rs_erp;

CREATE FUNCTION public.mini_queue_snapshot_floor(high xid8) RETURNS xid8
LANGUAGE sql IMMUTABLE STRICT SET search_path = pg_catalog AS $$
    SELECT greatest(high::text::numeric - 4096, 0)::text::xid8
$$;
ALTER FUNCTION public.mini_queue_snapshot_floor(xid8) OWNER TO mini_rs_erp_owner;
REVOKE EXECUTE ON FUNCTION public.mini_queue_snapshot_floor(xid8) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.mini_queue_snapshot_floor(xid8) TO mini_rs_erp;

CREATE FUNCTION public.mini_record_queue_key() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    old_order text;
    new_order text;
    cutoff xid8;
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        -- A NULL apparatus invalidates every baseline predating this commit.
        INSERT INTO public.mini_queue_snapshot_keys DEFAULT VALUES;
    ELSE
        IF TG_TABLE_NAME = 'mini_queue_states' THEN
            IF TG_OP <> 'INSERT' THEN old_order := OLD.order_id; END IF;
            IF TG_OP <> 'DELETE' THEN new_order := NEW.order_id; END IF;
            IF TG_OP = 'UPDATE' AND OLD.canonical_apparatus_id = NEW.canonical_apparatus_id
                AND old_order = new_order AND OLD.state = NEW.state THEN
                RETURN NULL;
            END IF;
        END IF;
        IF TG_OP <> 'INSERT' AND (TG_OP = 'DELETE'
            OR OLD.canonical_apparatus_id IS DISTINCT FROM NEW.canonical_apparatus_id
            OR old_order IS DISTINCT FROM new_order) THEN
            INSERT INTO public.mini_queue_snapshot_keys(apparatus, order_id)
            VALUES (OLD.canonical_apparatus_id, old_order);
        END IF;
        IF TG_OP <> 'DELETE' THEN
            INSERT INTO public.mini_queue_snapshot_keys(apparatus, order_id)
            VALUES (NEW.canonical_apparatus_id, new_order);
        END IF;
    END IF;
    IF nextval('public.mini_queue_snapshot_sweep') % 256 = 0 THEN
        cutoff := public.mini_queue_snapshot_floor(pg_current_xact_id());
        DELETE FROM public.mini_queue_snapshot_keys WHERE ctid IN (
            SELECT ctid FROM public.mini_queue_snapshot_keys WHERE writer < cutoff
            FOR UPDATE SKIP LOCKED
        );
    END IF;
    RETURN NULL;
END $$;
ALTER FUNCTION public.mini_record_queue_key() OWNER TO mini_rs_erp_owner;
REVOKE EXECUTE ON FUNCTION public.mini_record_queue_key() FROM PUBLIC, mini_rs_erp;

CREATE TRIGGER mini_snapshot_state_key AFTER INSERT OR UPDATE OR DELETE
ON public.mini_queue_states FOR EACH ROW EXECUTE FUNCTION public.mini_record_queue_key();
CREATE TRIGGER mini_snapshot_sequence_key AFTER INSERT OR UPDATE OR DELETE
ON public.mini_queue_sequences FOR EACH ROW EXECUTE FUNCTION public.mini_record_queue_key();
CREATE TRIGGER mini_snapshot_state_reset AFTER TRUNCATE ON public.mini_queue_states
FOR EACH STATEMENT EXECUTE FUNCTION public.mini_record_queue_key();
CREATE TRIGGER mini_snapshot_sequence_reset AFTER TRUNCATE ON public.mini_queue_sequences
FOR EACH STATEMENT EXECUTE FUNCTION public.mini_record_queue_key();
