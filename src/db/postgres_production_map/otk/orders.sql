SELECT m.map_json, COALESCE(d.number,'') AS document_number, 0::bigint AS sample_count
FROM mini_production_maps m
LEFT JOIN mini_order_document_numbers d ON d.order_id=m.id
WHERE m.id LIKE 'zakaz-%' AND m.map_json->>'id'=m.id
  AND ($1='' OR strpos(lower(concat_ws(' ',m.id,m.order_number,d.number,m.title,m.code,
            m.product_code,m.map_json->>'customer_name')),lower($1))>0)
  AND EXISTS (
      SELECT 1 FROM jsonb_array_elements(m.map_json->'nodes') n
      WHERE n->>'kind'='apparatus' AND n->>'apparatus_id' <> ''
        AND ($2='' OR n->>'apparatus_id'=$2))
ORDER BY m.created_at DESC,m.id
LIMIT 51 OFFSET $3
