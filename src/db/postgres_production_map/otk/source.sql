SELECT s.session_id, s.worker_ref, s.worker_display_name AS worker, s.worker_role,
       s.status, s.payload_json, '' AS hold_id
FROM mini_order_run_sessions s
WHERE s.order_id=$1 AND s.stage_node_id=$2 AND s.canonical_apparatus_id=$3
  AND s.status IN ('active','paused','frozen','roll_detached')
UNION ALL
SELECT '',actor_ref,actor_display_name,actor_role,status,'{}'::jsonb,hold_id
FROM mini_print_preflight_holds
WHERE order_id=$1 AND stage_node_id=$2 AND canonical_apparatus_id=$3
  AND status IN ('held','running','passed')
LIMIT 2
