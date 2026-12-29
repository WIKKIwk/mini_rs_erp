SELECT snapshot || jsonb_build_object('id',id::text,'order_id',order_id,
    'qr','OTK-'||id::text,'created_at',floor(extract(epoch FROM created_at))::bigint) AS sample
FROM mini_otk_samples
WHERE ($1='' OR order_id=$1) AND ($2::bigint=0 OR id=$2) AND ($3::bigint=0 OR id<$3)
ORDER BY id DESC LIMIT 51
