-- Zero is the initial version of existing rows. Subsequent versions identify
-- payloads, never commit order. Reusing an ID after DELETE gets a fresh token.
ALTER TABLE public.mini_production_maps
    ADD COLUMN map_payload_version bigint NOT NULL DEFAULT 0;

CREATE SEQUENCE public.mini_map_payload_versions;
ALTER SEQUENCE public.mini_map_payload_versions OWNER TO mini_rs_erp_owner;
REVOKE ALL ON public.mini_map_payload_versions FROM PUBLIC, mini_rs_erp;

CREATE FUNCTION public.mini_stamp_map_payload() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    -- JSONB equality folds numeric representations such as 1 and 1.0.
    -- Keep the exact representation consumed by the Rust decoder.
    IF TG_OP = 'UPDATE' AND OLD.id = NEW.id
       AND OLD.map_json::text COLLATE "C" = NEW.map_json::text COLLATE "C" THEN
        NEW.map_payload_version := OLD.map_payload_version;
    ELSE
        NEW.map_payload_version := nextval('public.mini_map_payload_versions');
    END IF;
    RETURN NEW;
END $$;
ALTER FUNCTION public.mini_stamp_map_payload() OWNER TO mini_rs_erp_owner;
REVOKE EXECUTE ON FUNCTION public.mini_stamp_map_payload() FROM PUBLIC, mini_rs_erp;

CREATE TRIGGER mini_stamp_map_payload
BEFORE INSERT OR UPDATE OF id, map_json, map_payload_version ON public.mini_production_maps
FOR EACH ROW EXECUTE FUNCTION public.mini_stamp_map_payload();
