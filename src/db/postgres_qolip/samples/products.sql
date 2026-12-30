WITH counts AS (
    SELECT item_code, count(*) AS sample_count, max(id) AS latest
    FROM mini_qolip_samples WHERE warehouse = ANY($1::text[]) GROUP BY item_code
)
SELECT coalesce(p.item_code,c.item_code) AS item_code,
       coalesce(p.name,s.snapshot->>'name') AS name,
       coalesce(p.customer,s.snapshot->>'customer') AS customer,
       coalesce(c.sample_count,0) AS sample_count,
       coalesce(floor(extract(epoch FROM s.created_at))::bigint,0) AS last_sample_at,
       p.item_code IS NOT NULL AS can_create
FROM mini_qolip_sample_products p FULL JOIN counts c USING (item_code)
LEFT JOIN mini_qolip_samples s ON s.id = c.latest
WHERE (CASE WHEN $2::boolean THEN c.latest IS NOT NULL ELSE p.item_code IS NOT NULL END)
  AND ($3 = '' OR strpos(lower(concat_ws(' ',coalesce(p.item_code,c.item_code),p.name,p.customer,
              s.snapshot->>'name',s.snapshot->>'customer')),lower($3)) > 0)
ORDER BY CASE WHEN $2 THEN c.latest END DESC, lower(p.name), coalesce(p.item_code,c.item_code)
LIMIT 51 OFFSET $4
