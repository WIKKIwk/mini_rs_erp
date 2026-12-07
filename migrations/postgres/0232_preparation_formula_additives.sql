-- Preserve existing revision keys and distinguish additive percentages from
-- base ratios in new revisions.
CREATE OR REPLACE FUNCTION public.mini_preparation_recipe_key(formulas JSONB) RETURNS BYTEA
LANGUAGE sql IMMUTABLE STRICT SET search_path = pg_catalog AS $$
    SELECT sha256(convert_to(COALESCE(jsonb_agg(jsonb_build_array(
        f->>'name', trim_scale((f->>'share_percent')::numeric),
        (SELECT COALESCE(jsonb_agg(
            CASE WHEN l->'additive' = 'true'::jsonb
                THEN jsonb_build_array(l->>'item_code', trim_scale((l->>'percent')::numeric), true)
                ELSE jsonb_build_array(l->>'item_code', trim_scale((l->>'percent')::numeric))
            END
            ORDER BY l->>'item_code' COLLATE "C", COALESCE(l->'additive' = 'true'::jsonb, false)), '[]'::jsonb)
         FROM jsonb_array_elements(f->'lines') l)
    ) ORDER BY f->>'name' COLLATE "C"), '[]'::jsonb)::text, 'UTF8'))
    FROM jsonb_array_elements(formulas) f
$$;
