-- A lower XID can commit after a higher one. Include transactions that
-- were still open at the previous snapshot, even after a listener gap.
WITH bounds AS MATERIALIZED (
    SELECT $1::text::pg_snapshot AS previous, pg_current_snapshot() AS current_view
), changed AS MATERIALIZED (
    SELECT k.apparatus, k.order_id
    FROM mini_queue_snapshot_keys k, bounds b
    WHERE k.writer >= pg_snapshot_xmin(b.previous)
      AND NOT pg_visible_in_snapshot(k.writer, b.previous)
    LIMIT 2049
), validity AS MATERIALIZED (
    SELECT current_view,
           pg_snapshot_xmin(previous) >= public.mini_queue_snapshot_floor(pg_snapshot_xmax(current_view))
           AND pg_snapshot_xmax(previous) <= pg_snapshot_xmax(current_view)
           AND (SELECT count(*) FROM changed) <= 2048
           AND NOT EXISTS (SELECT FROM changed WHERE apparatus IS NULL) AS ok
    FROM bounds
), keys AS MATERIALIZED (
    SELECT DISTINCT apparatus, order_id FROM changed WHERE (SELECT ok FROM validity)
)
SELECT CASE WHEN ok THEN 'cursor' ELSE 'reset' END AS id,
       to_jsonb(current_view::text) AS payload, NULL::text AS order_id
FROM validity
UNION ALL
SELECT 'q:' || k.apparatus,
       (SELECT jsonb_build_array(q.revision, q.order_ids)
        FROM mini_queue_sequences q WHERE q.canonical_apparatus_id = k.apparatus),
       NULL::text
FROM keys k WHERE k.order_id IS NULL
UNION ALL
SELECT 'd:' || k.apparatus,
       (SELECT to_jsonb(s.state) FROM mini_queue_states s
        WHERE s.canonical_apparatus_id = k.apparatus AND s.order_id = k.order_id),
       k.order_id
FROM keys k WHERE k.order_id IS NOT NULL
