-- The Rust audit still determines equality, order and the displayed spelling.
-- A fixed-size key keeps even long legacy payloads indexable.
CREATE FUNCTION mini_audit_qr_key(payload text) RETURNS bytea
LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE SET search_path = pg_catalog AS $$
    SELECT sha256(convert_to(nullif(translate(btrim(payload,
        U&'\0009\000A\000B\000C\000D\0020\0085\00A0\1680\2000\2001\2002\2003\2004\2005\2006\2007\2008\2009\200A\2028\2029\202F\205F\3000'),
        'ABCDEFGHIJKLMNOPQRSTUVWXYZ','abcdefghijklmnopqrstuvwxyz'), ''), 'UTF8'))
$$;
CREATE INDEX mini_batch_audit_qr ON mini_progress_batches (mini_audit_qr_key(qr_payload));
CREATE TABLE mini_audit_qr_groups (key bytea PRIMARY KEY, members bigint NOT NULL CHECK(members >= 0));
CREATE INDEX mini_duplicate_qr_groups ON mini_audit_qr_groups(key) WHERE members > 1;
INSERT INTO mini_audit_qr_groups
SELECT key, count(*) FROM (SELECT mini_audit_qr_key(qr_payload) AS key FROM mini_progress_batches) b
WHERE key IS NOT NULL GROUP BY key;

CREATE FUNCTION mini_update_audit_qr_groups() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    old_key bytea;
    new_key bytea;
    delta record;
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        DELETE FROM public.mini_audit_qr_groups;
        RETURN NULL;
    END IF;
    IF TG_OP <> 'INSERT' THEN old_key := public.mini_audit_qr_key(OLD.qr_payload); END IF;
    IF TG_OP <> 'DELETE' THEN new_key := public.mini_audit_qr_key(NEW.qr_payload); END IF;
    IF old_key IS NOT DISTINCT FROM new_key THEN RETURN NULL; END IF;

    FOR delta IN SELECT * FROM (VALUES (old_key,-1), (new_key,1)) AS d(key, n)
        WHERE d.key IS NOT NULL ORDER BY d.key
    LOOP
        IF delta.n = 1 THEN
            INSERT INTO public.mini_audit_qr_groups VALUES(delta.key,1)
            ON CONFLICT(key) DO UPDATE SET members=mini_audit_qr_groups.members+1;
        ELSE
            UPDATE public.mini_audit_qr_groups SET members=members-1 WHERE key=delta.key;
            DELETE FROM public.mini_audit_qr_groups WHERE key=delta.key AND members=0;
        END IF;
    END LOOP;
    RETURN NULL;
END $$;
CREATE TRIGGER mini_audit_qr_change AFTER INSERT OR DELETE OR UPDATE OF qr_payload ON mini_progress_batches
FOR EACH ROW EXECUTE FUNCTION mini_update_audit_qr_groups();
CREATE TRIGGER mini_audit_qr_reset AFTER TRUNCATE ON mini_progress_batches
FOR EACH STATEMENT EXECUTE FUNCTION mini_update_audit_qr_groups();
REVOKE ALL ON public.mini_audit_qr_groups FROM mini_rs_erp;
GRANT SELECT ON mini_audit_qr_groups TO mini_rs_erp;
REVOKE EXECUTE ON FUNCTION public.mini_update_audit_qr_groups() FROM PUBLIC, mini_rs_erp;
