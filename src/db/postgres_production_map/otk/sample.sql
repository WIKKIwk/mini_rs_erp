SELECT snapshot || jsonb_build_object('id',id::text,'order_id',order_id,
    'operation', (SELECT a.execution_profile_json->>'operation'
                  FROM mini_apparatus a WHERE a.id = s.snapshot->>'apparatus'),
    'qr',qr_code,'created_at',floor(extract(epoch FROM created_at))::bigint) AS sample
FROM mini_otk_samples s
WHERE ($1='' OR order_id=$1) AND ($2::text IS NULL OR qr_code=$2) AND ($3::bigint=0 OR id<$3)
ORDER BY id DESC LIMIT 51
