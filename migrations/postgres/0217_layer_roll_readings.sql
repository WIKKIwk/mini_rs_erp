-- Each reading mounts a roll at a counter position, or ends the last roll.
CREATE TABLE public.mini_layer_roll_readings (
    session_id text NOT NULL REFERENCES public.mini_order_run_sessions(session_id) ON DELETE CASCADE,
    layer integer NOT NULL CHECK (layer > 0),
    revision integer NOT NULL CHECK (revision > 0),
    counter_mm bigint NOT NULL CHECK (counter_mm >= 0),
    barcode text,
    stock_id text,
    material text,
    micron integer,
    actor_ref text NOT NULL,
    actor_name text NOT NULL,
    recorded_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (session_id, layer, revision),
    CHECK ((barcode IS NULL) = (stock_id IS NULL)
       AND (barcode IS NULL) = (material IS NULL)
       AND (barcode IS NULL) = (micron IS NULL))
);
ALTER TABLE public.mini_layer_roll_readings OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_layer_roll_readings FROM PUBLIC, mini_rs_erp;
GRANT SELECT, INSERT ON public.mini_layer_roll_readings TO mini_rs_erp;

-- A completion from any client must leave a final reading for tracked layers.
CREATE FUNCTION public.mini_check_roll_readings_closed() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM (
            SELECT DISTINCT ON (layer) barcode FROM public.mini_layer_roll_readings
            WHERE session_id = NEW.session_id ORDER BY layer, revision DESC
        ) last_reading WHERE barcode IS NOT NULL
    ) THEN
        RAISE EXCEPTION 'Final roll counter required' USING
            ERRCODE = '23514', CONSTRAINT = 'mini_layer_roll_counter_open';
    END IF;
    RETURN NEW;
END $$;
ALTER FUNCTION public.mini_check_roll_readings_closed() OWNER TO mini_rs_erp_owner;
CREATE TRIGGER mini_layer_roll_completion BEFORE UPDATE OF status ON public.mini_order_run_sessions
FOR EACH ROW WHEN (NEW.status = 'completed' AND OLD.status <> 'completed')
EXECUTE FUNCTION public.mini_check_roll_readings_closed();
