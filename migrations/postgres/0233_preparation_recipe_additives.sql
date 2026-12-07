ALTER TABLE mini_preparation_formula_variants
    ADD COLUMN additives JSONB NOT NULL DEFAULT '[]'::jsonb;
ALTER TABLE mini_preparation_formula_revisions
    ADD COLUMN additives JSONB NOT NULL DEFAULT '[]'::jsonb;

GRANT UPDATE (additives) ON public.mini_preparation_formula_variants TO mini_rs_erp;

-- An empty additive list keeps the identity of every existing revision.
CREATE FUNCTION public.mini_preparation_recipe_key(formulas JSONB, additives JSONB) RETURNS BYTEA
LANGUAGE sql IMMUTABLE STRICT SET search_path = pg_catalog AS $$
    SELECT CASE WHEN additives = '[]'::jsonb THEN public.mini_preparation_recipe_key(formulas)
        ELSE sha256(public.mini_preparation_recipe_key(formulas) ||
            public.mini_preparation_recipe_key(jsonb_build_array(jsonb_build_object('lines', additives))))
        END
$$;
GRANT EXECUTE ON FUNCTION public.mini_preparation_recipe_key(JSONB, JSONB) TO mini_rs_erp;
