SELECT o.calculation_json || jsonb_build_object(
    'id', o.id, 'item_code', i.code, 'product', i.name, 'name', i.name
)
FROM mini_orders o
JOIN mini_items i ON i.code = o.reuse_item_code
JOIN mini_production_maps m ON m.id = o.id
LEFT JOIN mini_production_order_creators creator ON creator.map_id = o.id
LEFT JOIN LATERAL (
    SELECT min(owner_key) AS owner_key, count(DISTINCT owner_key) AS owners
    FROM mini_order_creation_receipts WHERE map_id = o.id
) receipt ON creator.map_id IS NULL
CROSS JOIN LATERAL (
    SELECT CASE
        WHEN creator.map_id IS NOT NULL THEN creator.role || ':' || creator.principal_ref
        WHEN receipt.owners = 1 THEN receipt.owner_key
        WHEN receipt.owners = 0 THEN ''
    END AS owner_key
) origin
WHERE i.code = $2 AND ($3 = '' OR o.customer_ref = $3)
  AND ($4::text IS NULL OR o.id = $4)
  AND btrim(o.order_number) <> '' AND o.order_number = m.order_number
  AND o.calculation_json->>'order_number' = o.order_number
  AND o.calculation_json->>'source_map_id' = o.id
  AND btrim(o.customer_ref) <> '' AND o.customer_ref = o.calculation_json->>'customer_ref'
  AND coalesce(o.calculation_json->'products', '[]'::jsonb) = '[]'::jsonb
  AND coalesce(o.calculation_json->'combo', 'null'::jsonb) = 'null'::jsonb
  AND btrim(o.calculation_json->>'item_code') = o.product_code
  AND o.product_code = m.product_code
  AND (origin.owner_key = $1
    OR ($1 LIKE 'admin:%' AND (origin.owner_key = '' OR origin.owner_key LIKE 'telegram:%' OR origin.owner_key LIKE 'brigader:%'))
    OR ($1 LIKE 'brigader:%' AND (origin.owner_key LIKE 'admin:%' OR origin.owner_key LIKE 'telegram:%' OR origin.owner_key LIKE 'brigader:%'))
    OR ($1 LIKE 'sales_manager:%' AND origin.owner_key LIKE 'admin:%'))
ORDER BY o.created_at DESC, o.id DESC
LIMIT 1
