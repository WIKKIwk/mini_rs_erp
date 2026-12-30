SELECT snapshot || jsonb_build_object(
    'id',id::text, 'qr','QA-'||id::text, 'item_code',item_code, 'warehouse',warehouse,
    'created_at',floor(extract(epoch FROM created_at))::bigint
) AS sample
FROM mini_qolip_samples
WHERE warehouse = ANY($1::text[]) AND ($2 = '' OR item_code = $2)
  AND ($3::bigint = 0 OR id = $3) AND ($4::bigint = 0 OR id < $4)
ORDER BY id DESC LIMIT 51
