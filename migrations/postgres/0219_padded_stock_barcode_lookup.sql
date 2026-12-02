-- Ordinary rolls already use the unique lower(barcode) index from 0062.
-- Large installations may build this same partial index CONCURRENTLY ahead of the migration.
DO $$
DECLARE
    old_timeout text := current_setting('lock_timeout');
BEGIN
    IF to_regclass('public.idx_mini_raw_material_stock_padded_barcode') IS NULL THEN
        PERFORM set_config('lock_timeout', '2s', true);
        CREATE INDEX idx_mini_raw_material_stock_padded_barcode
            ON public.mini_raw_material_stock (lower(btrim(barcode)))
            WHERE barcode <> btrim(barcode);
        PERFORM set_config('lock_timeout', old_timeout, true);
    END IF;

    -- An interrupted concurrent build can leave an unusable index with this name.
    IF NOT EXISTS (
        SELECT FROM pg_index i
        JOIN pg_class c ON c.oid = i.indexrelid
        JOIN pg_am am ON am.oid = c.relam
        JOIN pg_opclass op ON op.oid = i.indclass[0]
        JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attname = 'barcode'
        WHERE i.indexrelid = 'public.idx_mini_raw_material_stock_padded_barcode'::regclass
          AND i.indrelid = 'public.mini_raw_material_stock'::regclass
          AND i.indisvalid AND i.indisready AND NOT i.indisunique
          AND am.amname = 'btree' AND i.indnatts = 1
          AND op.opcdefault AND op.opcintype = 'text'::regtype AND i.indcollation[0] = a.attcollation
          AND pg_get_indexdef(i.indexrelid, 1, false) = 'lower(btrim(barcode))'
          AND pg_get_expr(i.indpred, i.indrelid) = '(barcode <> btrim(barcode))'
    ) THEN
        RAISE EXCEPTION 'Invalid or incompatible idx_mini_raw_material_stock_padded_barcode';
    END IF;
END
$$;
