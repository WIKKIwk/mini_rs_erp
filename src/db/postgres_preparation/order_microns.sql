WITH wanted AS (
    SELECT requested.id, o.calculation_json
    FROM unnest($1::text[]) AS requested(id)
    LEFT JOIN mini_orders o ON o.id = requested.id
), specs AS (
    SELECT id, 0 AS source, calculation_json AS spec
    FROM wanted WHERE calculation_json IS NOT NULL
    UNION ALL
    SELECT w.id, 1, jsonb_build_object(
        'layers', p.layers_json,
        'first_layer_material', p.first_layer_material, 'first_layer_micron', p.first_layer_micron,
        'second_layer_material', p.second_layer_material, 'second_layer_micron', p.second_layer_micron,
        'third_layer_material', p.third_layer_material, 'third_layer_micron', p.third_layer_micron
    )
    FROM wanted w JOIN mini_order_products p ON p.order_id = w.id
    WHERE w.calculation_json IS NULL
    UNION ALL
    SELECT w.id, 2, t.payload_json
    FROM wanted w JOIN mini_quick_order_templates t
        ON btrim(COALESCE(t.payload_json->>'source_map_id','')) = w.id
    WHERE w.calculation_json IS NULL
      AND NOT EXISTS (SELECT 1 FROM mini_order_products p WHERE p.order_id = w.id)
), layer_specs AS (
    SELECT DISTINCT id, source, CASE
        WHEN jsonb_typeof(spec->'layers') = 'array' AND spec->'layers' <> '[]'::jsonb
            THEN spec->'layers'
        ELSE jsonb_build_array(
            jsonb_build_object('material', COALESCE(spec->>'first_layer_material',''), 'micron', COALESCE(spec->>'first_layer_micron','')),
            jsonb_build_object('material', COALESCE(spec->>'second_layer_material',''), 'micron', COALESCE(spec->>'second_layer_micron','')),
            jsonb_build_object('material', COALESCE(spec->>'third_layer_material',''), 'micron', COALESCE(spec->>'third_layer_micron',''))
        )
    END AS layers
    FROM specs
)
SELECT id, jsonb_agg(layers) FROM layer_specs
GROUP BY id, source HAVING source <> 2 OR count(*) = 1
