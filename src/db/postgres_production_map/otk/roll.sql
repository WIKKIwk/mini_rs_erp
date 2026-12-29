SELECT b.order_id,b.canonical_apparatus_id AS apparatus,b.session_id,b.batch_id,
       b.worker_role,b.worker_ref,b.worker_display_name AS worker,
       COALESCE(NULLIF(b.payload_json->>'stage_node_id',''),s.stage_node_id,'') AS stage
FROM mini_progress_batches b
LEFT JOIN mini_order_run_sessions s ON b.session_id=s.session_id AND b.order_id=s.order_id
  AND b.canonical_apparatus_id=s.canonical_apparatus_id
WHERE b.qr_payload=$1 AND b.order_id LIKE 'zakaz-%'
LIMIT 2
