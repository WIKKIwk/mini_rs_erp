-- Match a sampled machine, but count all samples opened by the order card.
WITH grouped AS (
    SELECT order_id, count(*) AS sample_count, max(id) AS latest_id
    FROM mini_otk_samples
    GROUP BY order_id
    HAVING $2 = '' OR bool_or(snapshot->>'apparatus' = $2)
)
SELECT coalesce(m.map_json, s.snapshot || jsonb_build_object('id', g.order_id)) AS map_json,
       coalesce(d.number, s.snapshot->>'document_order_number', '') AS document_number,
       g.sample_count
FROM grouped g
JOIN mini_otk_samples s ON s.id = g.latest_id
LEFT JOIN mini_production_maps m ON m.id = g.order_id AND m.map_json->>'id' = m.id
LEFT JOIN mini_order_document_numbers d ON d.order_id = g.order_id
WHERE $1 = '' OR strpos(lower(concat_ws(' ', g.order_id, m.order_number, d.number, m.title,
      m.code, m.product_code, m.map_json->>'customer_name', s.snapshot->>'order_number',
      s.snapshot->>'document_order_number', s.snapshot->>'title', s.snapshot->>'code',
      s.snapshot->>'customer_name')), lower($1)) > 0
ORDER BY g.latest_id DESC
LIMIT 51 OFFSET $3
