-- A writer might have started before the previous read and committed after it.
-- The (writer,kind,ref) index bounds the scan even after long idle periods.
WITH changed AS MATERIALIZED (
    SELECT kind,ref FROM mini_preparation_order_changes
    WHERE writer >= pg_snapshot_xmin($1::text::pg_snapshot)
      AND NOT pg_visible_in_snapshot(writer,$1::text::pg_snapshot)
), parents AS (
    SELECT ref AS id FROM changed WHERE kind='stock'
    UNION
    SELECT parent_stock_id FROM mini_raw_material_splits WHERE id IN
        (SELECT ref FROM changed WHERE kind='split')
), roots AS (
    SELECT id FROM parents
    UNION
    SELECT s.parent_stock_id FROM mini_raw_material_split_outputs o
    JOIN mini_raw_material_splits s ON s.id=o.split_id
    WHERE o.stock_id IN (SELECT id FROM parents)
), stocks AS (
    SELECT barcode,source_receipt_id FROM mini_raw_material_stock WHERE id IN (SELECT id FROM roots)
), barcodes AS (
    SELECT ref FROM changed WHERE kind='barcode'
    UNION SELECT lower(barcode) FROM stocks
), receipts AS MATERIALIZED (
    SELECT payload_json FROM mini_gscale_receipts WHERE (payload_json->>'actor_ref'=$2 OR payload_json ? 'opening_wip')
    AND payload_json->>'actor_role'='tayyorlov_masteri'
    AND EXISTS (SELECT 1 FROM changed WHERE kind IN ('receipt','stock','barcode','split'))
    AND (name IN (SELECT ref FROM changed WHERE kind='receipt' UNION SELECT source_receipt_id FROM stocks)
         OR lower(barcode) IN (SELECT ref FROM barcodes))
), jobs AS (
    SELECT ref FROM changed WHERE kind='job'
    UNION SELECT payload_json->>'cutting_job_id' FROM receipts
)
SELECT kind,ref FROM changed WHERE kind IN ('order','label','reset')
UNION SELECT 'order',payload_json#>>'{order_assignment,order_id}' FROM receipts
UNION SELECT 'order',order_id FROM mini_raw_material_events
    WHERE barcode_key IN (SELECT ref FROM barcodes)
      AND event_type='receipt_posted' AND source_type='gscale_receipt'
UNION SELECT 'order',o->>'order_id' FROM mini_preparation_cutting_jobs j
    CROSS JOIN LATERAL jsonb_array_elements(j.plan->'orders') o
    WHERE EXISTS (SELECT 1 FROM jobs WHERE ref IS NOT NULL)
      AND j.submitted_by=$2 AND j.id::text IN (SELECT ref FROM jobs)
