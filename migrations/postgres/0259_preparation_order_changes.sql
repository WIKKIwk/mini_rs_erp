-- Invalidation keys, never business state. Match committed transactions against
-- the reader's previous MVCC snapshot, including late commits of older XIDs.
CREATE TABLE mini_preparation_order_changes (
    writer xid8 NOT NULL,
    kind text NOT NULL,
    ref text NOT NULL
);
-- Variable-length template labels must not hit PostgreSQL's index tuple limit.
CREATE UNIQUE INDEX mini_prep_changes_by_writer ON mini_preparation_order_changes(writer, kind, md5(ref));
GRANT SELECT ON mini_preparation_order_changes TO mini_rs_erp;

CREATE FUNCTION mini_preparation_change_floor() RETURNS xid8
LANGUAGE sql STABLE AS $$
    SELECT greatest(0, pg_snapshot_xmin(pg_current_snapshot())::text::numeric - 65536)::text::xid8
$$;

CREATE FUNCTION mini_track_preparation_orders() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    writer_id xid8 := pg_current_xact_id();
    r record;
    k text;
    refs text[];
BEGIN
    IF TG_OP = 'UPDATE' THEN
        IF TG_TABLE_NAME = 'mini_production_maps' THEN
            IF (OLD.id,OLD.lifecycle_status,OLD.created_at,OLD.map_json) IS NOT DISTINCT FROM
               (NEW.id,NEW.lifecycle_status,NEW.created_at,NEW.map_json) THEN RETURN NULL; END IF;
        ELSIF TG_TABLE_NAME = 'mini_orders' THEN
            IF (OLD.id,OLD.calculation_json) IS NOT DISTINCT FROM
               (NEW.id,NEW.calculation_json) THEN RETURN NULL; END IF;
        ELSIF TG_TABLE_NAME = 'mini_preparation_cutting_jobs' THEN
            IF (OLD.plan,OLD.submitted_by,OLD.status,OLD.control_state) IS NOT DISTINCT FROM
               (NEW.plan,NEW.submitted_by,NEW.status,NEW.control_state) THEN RETURN NULL; END IF;
        END IF;
    END IF;
    IF TG_OP = 'TRUNCATE' THEN
        INSERT INTO public.mini_preparation_order_changes VALUES (writer_id,'reset','*') ON CONFLICT DO NOTHING;
    ELSE
        FOR i IN 1..2 LOOP
            IF i = 1 THEN
                IF TG_OP = 'INSERT' THEN CONTINUE; END IF;
                r := OLD;
            ELSE
                IF TG_OP = 'DELETE' THEN CONTINUE; END IF;
                r := NEW;
            END IF;
            k := 'order';
            CASE TG_TABLE_NAME
            WHEN 'mini_production_maps','mini_orders' THEN
                refs := ARRAY[r.id];
            WHEN 'mini_order_products','mini_order_document_numbers','mini_preparation_cut_acknowledgements' THEN
                refs := ARRAY[r.order_id];
            WHEN 'mini_quick_order_templates' THEN
                refs := ARRAY[regexp_replace(btrim(r.payload_json->>'source_map_id'),'^template-','')];
                -- Same fallback keys as order_customers::fill_customers. Capture
                -- both sides of edits so a previously matching label can vanish.
                INSERT INTO public.mini_preparation_order_changes
                    SELECT writer_id,'label',v FROM unnest(ARRAY[
                        btrim(r.payload_json->>'order_number'), btrim(r.payload_json->>'code'),
                        lower(btrim(r.payload_json->>'item_code')),lower(btrim(r.payload_json->>'product')),
                        lower(btrim(r.payload_json#>>'{products,0,item_code}')),
                        (SELECT lower(btrim(string_agg(btrim(coalesce(p->>'product','')),' + ' ORDER BY ordinal)))
                         FROM jsonb_array_elements(CASE WHEN jsonb_typeof(r.payload_json->'products')='array'
                            THEN r.payload_json->'products' ELSE '[]'::jsonb END) WITH ORDINALITY product(p,ordinal))
                    ]) v WHERE v<>'' ON CONFLICT DO NOTHING;
            WHEN 'mini_preparation_cutting_jobs' THEN
                refs := ARRAY(SELECT o->>'order_id' FROM jsonb_array_elements(r.plan->'orders') o);
            WHEN 'mini_gscale_receipts' THEN
                IF r.payload_json->>'actor_role' IS DISTINCT FROM 'tayyorlov_masteri' THEN CONTINUE; END IF;
                INSERT INTO public.mini_preparation_order_changes
                    SELECT writer_id,'job',r.payload_json->>'cutting_job_id'
                    WHERE r.payload_json->>'cutting_job_id' IS NOT NULL ON CONFLICT DO NOTHING;
                INSERT INTO public.mini_preparation_order_changes VALUES (writer_id,'barcode',lower(r.barcode)) ON CONFLICT DO NOTHING;
                refs := ARRAY[r.payload_json#>>'{order_assignment,order_id}'];
            WHEN 'mini_raw_material_events' THEN
                IF r.event_type <> 'receipt_posted' OR r.source_type <> 'gscale_receipt' THEN CONTINUE; END IF;
                INSERT INTO public.mini_preparation_order_changes VALUES (writer_id,'barcode',lower(r.barcode)) ON CONFLICT DO NOTHING;
                refs := ARRAY[r.order_id];
            WHEN 'mini_raw_material_stock' THEN
                k := 'receipt';
                refs := ARRAY[r.source_receipt_id];
                IF r.payload_json ? 'guided_roll' THEN
                    INSERT INTO public.mini_preparation_order_changes VALUES (writer_id,'stock',r.id) ON CONFLICT DO NOTHING;
                END IF;
                INSERT INTO public.mini_preparation_order_changes VALUES (writer_id,'barcode',lower(r.barcode)) ON CONFLICT DO NOTHING;
            WHEN 'mini_raw_material_splits' THEN
                k := 'stock';
                refs := ARRAY[r.parent_stock_id];
            WHEN 'mini_preparation_work_corrections' THEN
                k := 'split';
                refs := ARRAY[r.split_id];
            END CASE;
            INSERT INTO public.mini_preparation_order_changes
                SELECT writer_id,k,v FROM unnest(refs) v WHERE v <> '' ON CONFLICT DO NOTHING;
        END LOOP;
    END IF;
    -- Constant payload is coalesced by PostgreSQL at commit.
    PERFORM pg_notify('mini_preparation_orders_live','changed');
    -- Opportunistic pruning. Older clients will rebuild from a fresh snapshot.
    IF random() < 0.002 THEN
        DELETE FROM public.mini_preparation_order_changes WHERE writer < public.mini_preparation_change_floor();
    END IF;
    RETURN NULL;
END $$;

DO $$
DECLARE t text;
BEGIN
    FOREACH t IN ARRAY ARRAY[
        'mini_production_maps','mini_orders','mini_order_products','mini_order_document_numbers',
        'mini_preparation_cut_acknowledgements','mini_quick_order_templates','mini_preparation_cutting_jobs',
        'mini_gscale_receipts','mini_raw_material_events','mini_raw_material_stock',
        'mini_raw_material_splits','mini_preparation_work_corrections'
    ] LOOP
        EXECUTE format('CREATE TRIGGER mini_preparation_track AFTER INSERT OR DELETE OR UPDATE ON %I
            FOR EACH ROW EXECUTE FUNCTION mini_track_preparation_orders()', t);
        EXECUTE format('CREATE TRIGGER mini_preparation_reset AFTER TRUNCATE ON %I
            FOR EACH STATEMENT EXECUTE FUNCTION mini_track_preparation_orders()', t);
    END LOOP;
END $$;

-- A delta must not expand every historical cutting plan or read the full stock
-- journal to find the receipts for a single changed order.
CREATE INDEX mini_prep_job_order_ids ON mini_preparation_cutting_jobs
    USING gin (jsonb_path_query_array(plan, '$.orders[*].order_id'));
CREATE INDEX mini_prep_receipt_job ON mini_gscale_receipts ((payload_json->>'cutting_job_id'))
    WHERE status='submitted' AND payload_json->>'actor_role'='tayyorlov_masteri';
CREATE INDEX mini_prep_receipt_order ON mini_gscale_receipts ((payload_json#>>'{order_assignment,order_id}'))
    WHERE status='submitted' AND payload_json->>'actor_role'='tayyorlov_masteri';
CREATE INDEX mini_prep_receipt_barcode ON mini_gscale_receipts (lower(barcode));
CREATE INDEX mini_prep_event_order ON mini_raw_material_events (order_id,barcode_key)
    WHERE event_type='receipt_posted' AND source_type='gscale_receipt';
