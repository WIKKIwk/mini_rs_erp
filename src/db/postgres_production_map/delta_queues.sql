-- The notification bus can coalesce writes or miss changes during reconnect.
-- Compare against the actual committed data in one statement. Do not trust
-- timestamps or sequence revisions alone (deletion/recreation can reuse them).
WITH projections AS (
    SELECT 'q:' || canonical_apparatus_id AS id,
           jsonb_build_array(revision, order_ids) AS payload
    FROM mini_queue_sequences
    UNION ALL
    SELECT 's:' || canonical_apparatus_id,
           jsonb_object_agg(order_id, state)
    FROM mini_queue_states
    GROUP BY canonical_apparatus_id
), current_rows AS MATERIALIZED (
    SELECT id, payload, encode(sha256(convert_to(payload::text, 'UTF8')), 'hex') AS stamp
    FROM projections
)
SELECT coalesce(c.id, k.key) AS id, c.payload, c.stamp
FROM current_rows c
FULL JOIN jsonb_each_text($1::jsonb) k ON k.key = c.id
WHERE c.stamp IS DISTINCT FROM k.value
