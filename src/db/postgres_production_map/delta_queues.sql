-- Capture the cursor and both projections under the same statement snapshot.
-- Older schemas (including isolated fixtures) can only use full snapshots.
SELECT 'cursor' AS id, CASE WHEN to_regclass('mini_queue_snapshot_keys') IS NOT NULL
    THEN to_jsonb(pg_current_snapshot()::text) END AS payload
UNION ALL
SELECT 'q:' || canonical_apparatus_id, jsonb_build_array(revision, order_ids)
FROM mini_queue_sequences
UNION ALL
SELECT 's:' || canonical_apparatus_id, jsonb_object_agg(order_id, state)
FROM mini_queue_states
GROUP BY canonical_apparatus_id
