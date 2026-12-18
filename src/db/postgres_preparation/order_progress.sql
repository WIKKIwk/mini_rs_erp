-- Continues production_journal.sql. Final rolls already include both rezka stages.
, pending_stock AS (
    SELECT c.batch_id, sum(s.length_m * CASE
        WHEN s.barcode = r.epc THEN (c.allocation->>'lanes')::numeric
        ELSE (SELECT count(*) FROM jsonb_array_elements(s.payload_json#>'{guided_roll,lanes}') lane
              WHERE lane->>'order_id'=c.order_id) END) AS wide
    FROM cutting_plans c
    JOIN rolls r ON r.cutting_job_id=c.job_id::text AND r.order_id=''
    JOIN mini_raw_material_stock s ON s.source_receipt_id=r.receipt_name
    WHERE c.order_id=ANY($2::text[]) AND s.qty>0 AND s.status NOT IN ('consumed','deleted')
      AND (s.barcode=r.epc OR (s.payload_json ? 'guided_roll'
           AND COALESCE(s.payload_json->>'cutting_order_id','')=''))
    GROUP BY c.batch_id
)
SELECT c.order_id, c.plan->>'material_id' AS material, (c.plan->>'micron')::int AS micron,
    COALESCE((c.plan->>'mixed_materials')::boolean,false) AS mixed,
    CASE WHEN b.active AND j.control_state<>'cancelled' THEN (c.allocation->>'metres')::float8
         ELSE 0::float8 END AS planned,
    j.status IN ('in_progress','paused') AS running,
    b.total_length_m::float8 AS ready, COALESCE(p.wide,0)::float8 AS wide, c.job_id
FROM cutting_plans c JOIN journal_batches b USING(batch_id)
JOIN mini_preparation_cutting_jobs j ON j.id=c.job_id
LEFT JOIN pending_stock p USING(batch_id)
WHERE c.order_id=ANY($2::text[]) AND c.job_id IS DISTINCT FROM $3::bigint
UNION ALL
SELECT r.order_id, COALESCE(NULLIF(r.preparation_formula->>'material_id',''),r.item_code),
    COALESCE(r.micron,0)::int,false,0::float8,false,COALESCE(r.length_m,0)::float8,0::float8,0::bigint
FROM rolls r WHERE r.order_id=ANY($2::text[]) AND COALESCE(r.cutting_job_id,'')=''
