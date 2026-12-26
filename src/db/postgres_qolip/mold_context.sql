-- Only codes already visible to the caller. A held plate can have both a
-- borrower and a different current operator. Never infer one from the other.
selected AS (
 SELECT s.qolip_code, lower(btrim(s.qolip_code)) AS k, s.qolip_set_id AS sid,
        s.payload_json AS data
 FROM mini_qolip_product_specs s WHERE lower(btrim(s.qolip_code)) = ANY($1)
), stock AS (
 SELECT DISTINCT lower(btrim(qolip_code)) AS k FROM mini_qolip_locations
 WHERE quantity > 0 AND btrim(inventory_transfer_id) = '' AND lower(btrim(qolip_code)) = ANY($1)
), sizes AS (
 SELECT qolip_set_id, count(*) AS n FROM mini_qolip_product_specs GROUP BY 1
), links AS (
 SELECT m.k, jsonb_agg(jsonb_build_object(
      'code', i.code, 'name', i.name, 'is_extension', e.is_extension,
      'color', COALESCE(m.data->'ink_by_product'->>e.item_code_key, m.data->>'color', '')
    ) ORDER BY i.name,i.code) AS products
 FROM selected m JOIN mini_qolip_effective_product_molds e ON e.qolip_code_key=m.k
 JOIN mini_items i ON i.code=e.item_code GROUP BY m.k
), runs AS (
 SELECT lower(btrim(c.code)) AS k, jsonb_agg(jsonb_build_object(
    'order_id', r.order_id, 'product', p.title, 'item_code', p.product_code,
    'worker', r.worker_display_name, 'status', r.status,
    'apparatus', COALESCE(a.name, r.apparatus)
 ) ORDER BY r.updated_at DESC) AS usage
 FROM mini_order_run_sessions r
 JOIN mini_production_maps p ON p.id=r.order_id
 LEFT JOIN mini_apparatus a ON a.id=r.canonical_apparatus_id
 CROSS JOIN LATERAL (
    SELECT r.payload_json->>'qolip_code' AS code
    UNION SELECT jsonb_array_elements_text(CASE WHEN jsonb_typeof(r.payload_json->'qolip_codes')='array'
      THEN r.payload_json->'qolip_codes' ELSE '[]'::jsonb END)
 ) c
 WHERE r.status IN ('active','paused','frozen','roll_detached')
 AND r.payload_json->>'qolip_lock_owner'='true' AND lower(btrim(c.code)) = ANY($1)
 GROUP BY 1
)
SELECT m.k, jsonb_build_object('set_id',m.sid,'set_name',n.name,'set_size',z.n,
 'reason',u.reason, 'source',u.in_use_source,'in_stock',stock.k IS NOT NULL AND u.reason IS NULL,
 'products',COALESCE(l.products,'[]'::jsonb),'usage',COALESCE(r.usage,'[]'::jsonb))
FROM selected m LEFT JOIN sizes z ON z.qolip_set_id=m.sid
LEFT JOIN mini_qolip_set_names n ON n.set_id=m.sid
LEFT JOIN unavailable u ON u.code_key=m.k LEFT JOIN stock ON stock.k=m.k
LEFT JOIN links l ON l.k=m.k LEFT JOIN runs r ON r.k=m.k
