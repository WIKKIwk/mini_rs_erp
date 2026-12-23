WITH raw_batches AS (
    SELECT 'batch:'||batch_id AS batch_id, payload_json, updated_at AS recorded_at, 0 AS priority
    FROM mini_rps_batches WHERE owner_key='tayyorlov_masteri:'||$1 AND owner_role='tayyorlov_masteri' AND owner_ref=$1
    UNION ALL
    SELECT 'batch:'||batch_id, payload_json, completed_at, 1
    FROM mini_rps_batch_history WHERE owner_key='tayyorlov_masteri:'||$1 AND owner_role='tayyorlov_masteri' AND owner_ref=$1
), batches AS MATERIALIZED (
    SELECT DISTINCT ON (batch_id) batch_id, payload_json,
        COALESCE(payload_json#>>'{order_assignment,order_id}','') AS order_id,
        COALESCE(payload_json->>'batch_code','') AS batch_code,
        COALESCE((payload_json->>'active')::boolean,false) AS active,
        COALESCE(NULLIF(payload_json->>'created_at','')::timestamptz,recorded_at) AS started_at,
        COALESCE(NULLIF(payload_json->>'updated_at','')::timestamptz,recorded_at) AS updated_at
    FROM raw_batches ORDER BY batch_id,priority,recorded_at DESC
), batch_prints AS MATERIALIZED (
    SELECT DISTINCT ON (lower(printed.entry->>'epc'))
        lower(printed.entry->>'epc') AS epc_key,b.batch_id,b.order_id,printed.entry
    FROM batches b CROSS JOIN LATERAL jsonb_array_elements(
        CASE WHEN jsonb_typeof(b.payload_json->'prints')='array'
            THEN b.payload_json->'prints' ELSE '[]'::jsonb END) printed(entry)
    WHERE btrim(COALESCE(printed.entry->>'epc',''))<>''
    ORDER BY lower(printed.entry->>'epc'),
        COALESCE(NULLIF(printed.entry->>'printed_at','')::timestamptz,b.started_at),b.batch_id
), confirmed AS MATERIALIZED (
    SELECT r.payload_json#>>'{opening_wip,material_id}' AS opening_material,
        COALESCE((r.payload_json#>>'{order_assignment,astatka,metres}')::numeric,0) AS astatka_m,
        r.barcode AS epc,r.name AS receipt_name,r.payload_json->>'cutting_job_id' AS cutting_job_id,
        COALESCE(NULLIF(e.order_id,''),NULLIF(r.payload_json#>>'{order_assignment,order_id}',''),'') AS order_id,
        COALESCE(NULLIF(e.item_code,''),r.item_code) AS item_code,
        COALESCE(NULLIF(e.item_name,''),NULLIF(r.payload_json->>'item_name',''),r.item_code) AS item_name,
        COALESCE(NULLIF(e.warehouse,''),r.warehouse) AS warehouse,
        COALESCE(e.qty_delta,NULLIF(p.entry->>'net_qty','')::numeric,r.qty)::numeric AS net_kg,
        NULLIF(p.entry->>'gross_qty','')::numeric AS gross_kg,
        COALESCE(NULLIF(e.payload_json->>'length_m','')::numeric,r.length_m) AS length_m,
        COALESCE(NULLIF(e.payload_json->>'width_mm','')::numeric,r.width_mm) AS width_mm,
        COALESCE(NULLIF(e.payload_json->>'micron','')::numeric,r.micron) AS micron,
        COALESCE(e.occurred_at,NULLIF(p.entry->>'printed_at','')::timestamptz,r.submitted_at,r.created_at) AS printed_at,
        COALESCE(NULLIF(e.payload_json->'preparation_formula','null'::jsonb),
            NULLIF(r.payload_json#>'{order_assignment,preparation_formula}','null'::jsonb)) AS preparation_formula,
        p.batch_id AS recorded_batch_id,p.order_id AS batch_order_id
    FROM mini_gscale_receipts r
    LEFT JOIN batch_prints p ON p.epc_key=lower(r.barcode)
    LEFT JOIN LATERAL (
        SELECT event.order_id,event.item_code,event.item_name,event.warehouse,event.qty_delta,
            event.payload_json,event.occurred_at
        FROM mini_raw_material_events event
        WHERE event.barcode_key=lower(r.barcode) AND event.event_type='receipt_posted'
            AND event.source_type='gscale_receipt'
        ORDER BY event.occurred_at,event.event_id LIMIT 1
    ) e ON true
    WHERE r.status='submitted' AND r.payload_json->>'actor_role'='tayyorlov_masteri'
        AND r.payload_json->>'actor_ref'=$1
        AND NOT (r.payload_json ? 'opening_wip' AND r.payload_json ? 'stock_soft_deleted')
), rolls AS MATERIALIZED (
    SELECT *,COALESCE(length_m,0) - CASE WHEN opening_material IS NOT NULL THEN astatka_m ELSE 0 END AS order_length_m,
        COALESCE(recorded_batch_id,'receipt:'||epc) AS batch_id,
        CASE WHEN recorded_batch_id IS NOT NULL AND batch_order_id=order_id
            THEN recorded_batch_id ELSE 'receipt:'||epc END AS order_batch_id
    FROM confirmed
), batch_rolls AS (
    SELECT r.*, bucket.order_view,bucket.id AS display_batch_id
    FROM rolls r CROSS JOIN LATERAL (VALUES (false,r.batch_id),(true,r.order_batch_id)) bucket(order_view,id)
), roll_stats AS (
    SELECT order_view,display_batch_id,count(*) AS roll_count,sum(net_kg) AS total_net_kg,
        COALESCE(sum(length_m),0) AS total_length_m,max(printed_at) AS last_activity_at,
        string_agg(DISTINCT item_code,', ' ORDER BY item_code) AS item_code,
        string_agg(DISTINCT item_name,', ' ORDER BY item_name) AS item_name,
        string_agg(DISTINCT warehouse,', ' ORDER BY warehouse) AS warehouse
    FROM batch_rolls GROUP BY order_view,display_batch_id
), batch_views AS (
    SELECT mode.order_view,b.batch_id,b.order_id,b.batch_code,COALESCE(s.item_code,b.payload_json->>'item_code','') AS item_code,
        COALESCE(s.item_name,NULLIF(b.payload_json->>'item_name',''),b.payload_json->>'item_code','') AS item_name,
        COALESCE(s.warehouse,b.payload_json->>'warehouse','') AS warehouse,b.active,b.started_at,
        CASE WHEN b.active THEN NULL ELSE b.updated_at END AS ended_at,
        GREATEST(b.updated_at,s.last_activity_at) AS last_activity_at,
        COALESCE(s.roll_count,0) AS roll_count,COALESCE(s.total_net_kg,0) AS total_net_kg,
        COALESCE(s.total_length_m,0) AS total_length_m,
        NULLIF(b.payload_json#>'{order_assignment,preparation_formula}','null'::jsonb) AS preparation_formula
    FROM batches b CROSS JOIN (VALUES (false),(true)) mode(order_view)
    LEFT JOIN roll_stats s ON s.display_batch_id=b.batch_id AND s.order_view=mode.order_view
    UNION ALL
    SELECT r.order_view,r.display_batch_id,r.order_id,CASE WHEN r.opening_material IS NOT NULL THEN 'Opening WIP' ELSE '' END,r.item_code,r.item_name,r.warehouse,false,r.printed_at,r.printed_at,
        r.printed_at,1,r.net_kg,CASE WHEN r.order_view THEN r.order_length_m ELSE COALESCE(r.length_m,0) END,r.preparation_formula
    FROM batch_rolls r WHERE r.display_batch_id='receipt:'||r.epc
), cutting_plans AS MATERIALIZED (
    SELECT j.id AS job_id, o->>'order_id' AS order_id, o AS allocation,
        'cut:'||j.id||':'||(o->>'order_id') AS batch_id,
        j.plan,j.status,j.submitted_at,j.started_at,j.completed_at
    FROM mini_preparation_cutting_jobs j CROSS JOIN LATERAL jsonb_array_elements(j.plan->'orders') o
    WHERE j.submitted_by=$1 AND o->>'order_id'<>''
), cutting_outputs AS MATERIALIZED (
    -- A worker can record a finished order roll directly on the job.
    SELECT c.batch_id,r.epc,r.width_mm,r.length_m-r.astatka_m AS length_m,r.net_kg,r.printed_at,NULL::text AS parent_epc
    FROM cutting_plans c JOIN rolls r ON r.cutting_job_id=c.job_id::text AND r.order_id=c.order_id
    UNION ALL
    -- For a shared wide roll, use the measured outputs of the committed split.
    SELECT c.batch_id,child->>'barcode',(child->>'width_mm')::numeric,
        (child->>'length_m')::numeric - COALESCE((child#>>'{astatka,metres}')::numeric,0),
        (child->>'kg')::numeric,s.created_at,r.epc
    FROM rolls r JOIN mini_raw_material_stock stock ON stock.barcode=r.epc
    JOIN mini_current_raw_material_splits s ON s.parent_stock_id=stock.id
    CROSS JOIN LATERAL jsonb_array_elements(s.response_json->'outputs') child
    JOIN cutting_plans c ON c.order_id=child->>'order_id' AND c.job_id::text=r.cutting_job_id
    WHERE r.order_id=''
    UNION ALL
    -- An intermediate guided roll retains the root receipt and only its own lanes.
    SELECT c.batch_id,child->>'barcode',(child->>'width_mm')::numeric,
        (child->>'length_m')::numeric - COALESCE((child#>>'{astatka,metres}')::numeric,0),
        (child->>'kg')::numeric,s.created_at,r.epc
    FROM rolls r JOIN mini_raw_material_stock root ON root.barcode=r.epc
    JOIN mini_current_raw_material_splits first_split ON first_split.parent_stock_id=root.id
    CROSS JOIN LATERAL jsonb_array_elements(first_split.response_json->'outputs') first_output
    JOIN mini_raw_material_stock intermediate ON intermediate.id=first_output->>'stock_id'
    JOIN mini_current_raw_material_splits s ON s.parent_stock_id=intermediate.id
    CROSS JOIN LATERAL jsonb_array_elements(s.response_json->'outputs') child
    JOIN cutting_plans c ON c.order_id=child->>'order_id' AND c.job_id::text=r.cutting_job_id
    WHERE r.order_id='' AND intermediate.payload_json ? 'guided_roll'
), journal_batches AS MATERIALIZED (
    SELECT b.* FROM batch_views b WHERE b.order_view AND b.order_id<>''
        AND NOT EXISTS (SELECT 1 FROM cutting_outputs o WHERE o.parent_epc IS NULL
                        AND b.batch_id='receipt:'||o.epc)
    UNION ALL
    SELECT true,c.batch_id,c.order_id,'',c.plan->>'material_id',c.plan->>'material_name',
        COALESCE(c.plan->>'warehouse',''),c.status<>'completed',c.submitted_at,c.completed_at,
        GREATEST(c.completed_at,c.started_at,c.submitted_at,stats.last_output),
        COALESCE(stats.roll_count,0),COALESCE(stats.net_kg,0),COALESCE(stats.length_m,0),c.plan->'preparation_formula'
    FROM cutting_plans c LEFT JOIN (
        SELECT batch_id,count(*) AS roll_count,sum(net_kg) AS net_kg,
            sum(length_m) AS length_m,max(printed_at) AS last_output
        FROM cutting_outputs GROUP BY batch_id
    ) stats USING (batch_id)
), production_batches AS (
    SELECT * FROM batch_views WHERE NOT order_view
    UNION ALL
    SELECT * FROM journal_batches j WHERE starts_with(j.batch_id,'receipt:')
        AND EXISTS (SELECT 1 FROM rolls r WHERE r.order_batch_id=j.batch_id AND r.batch_id<>j.batch_id)
), order_stats AS (
    SELECT b.order_id,count(*) AS batch_count,count(*) FILTER (WHERE active) AS active_batch_count,
        sum(roll_count) AS roll_count,sum(total_net_kg) AS total_net_kg,
        sum(total_length_m) AS total_length_m,max(last_activity_at) AS last_activity_at,
        string_agg(concat_ws(' ',item_code,item_name,preparation_formula->>'variant_name'),' ') AS materials_search
    FROM journal_batches b GROUP BY b.order_id
), journal_orders AS MATERIALIZED (
    SELECT s.*,COALESCE(NULLIF(m.code,''),NULLIF(m.order_number,''),NULLIF(o.code,''),NULLIF(o.order_number,''),NULLIF(cp.allocation->>'code',''),s.order_id) AS order_code,
        COALESCE(NULLIF(m.title,''),NULLIF(o.product_name,''),NULLIF(cp.allocation->>'title',''),s.order_id) AS order_title,
        COALESCE(NULLIF(m.map_json->>'customer_name',''),o.customer_name,'') AS customer_name
    FROM order_stats s LEFT JOIN mini_production_maps m ON m.id=s.order_id
    LEFT JOIN mini_orders o ON o.id=s.order_id
    LEFT JOIN (SELECT DISTINCT ON (order_id) order_id,allocation FROM cutting_plans ORDER BY order_id,job_id DESC) cp
        ON cp.order_id=s.order_id
)
