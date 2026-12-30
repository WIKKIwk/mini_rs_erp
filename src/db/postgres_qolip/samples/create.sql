INSERT INTO mini_qolip_samples (item_code, warehouse, actor_ref, request_id, snapshot)
SELECT item_code, $2, $3, $4, jsonb_build_object('name',name,'customer',customer,'actor',$5::text)
FROM mini_qolip_sample_products WHERE item_code = $1
ON CONFLICT (actor_ref, request_id) DO NOTHING
RETURNING qr_code
