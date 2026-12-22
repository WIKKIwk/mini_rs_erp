-- Restrict the shared journal before its materialized CTEs, including both
-- direct receipts and shared/guided rolls whose root has no order assignment.
WITH mini_preparation_cutting_jobs AS MATERIALIZED (
    SELECT j.id,j.submitted_by,j.submitted_at,j.started_at,j.completed_at,j.status,j.control_state,
        jsonb_set(j.plan,'{orders}',selected.orders) AS plan
    FROM public.mini_preparation_cutting_jobs j
    CROSS JOIN LATERAL (
        SELECT jsonb_agg(o) AS orders FROM jsonb_array_elements(j.plan->'orders') o
        WHERE o->>'order_id'=ANY($2::text[])
    ) selected
    WHERE j.submitted_by=$1 AND selected.orders IS NOT NULL
      AND jsonb_path_query_array(j.plan, '$.orders[*].order_id') ?| $2::text[]
), assigned_receipts AS NOT MATERIALIZED (
    SELECT * FROM public.mini_gscale_receipts
    WHERE payload_json->>'actor_ref'=$1 AND status='submitted'
      AND payload_json->>'actor_role'='tayyorlov_masteri'
), mini_gscale_receipts AS (
    SELECT * FROM assigned_receipts WHERE name IN (
        SELECT name FROM assigned_receipts WHERE payload_json->>'cutting_job_id'
            IN (SELECT id::text FROM mini_preparation_cutting_jobs)
        UNION ALL SELECT name FROM assigned_receipts
            WHERE payload_json#>>'{order_assignment,order_id}'=ANY($2::text[])
        UNION ALL SELECT name FROM assigned_receipts WHERE lower(barcode) IN (
            SELECT barcode_key FROM mini_raw_material_events
            WHERE event_type='receipt_posted' AND source_type='gscale_receipt' AND order_id=ANY($2::text[]))
    )
-- Print batches only supply weight, timestamps and batch labels. Metre
-- allocations use confirmed receipts, their events and committed splits.
), mini_rps_batches AS (SELECT * FROM public.mini_rps_batches WHERE false),
mini_rps_batch_history AS (SELECT * FROM public.mini_rps_batch_history WHERE false),
