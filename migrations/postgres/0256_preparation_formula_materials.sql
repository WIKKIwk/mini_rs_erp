SET LOCAL lock_timeout = '5s';

-- The original material remains the recipe's identity and editing scope.
ALTER TABLE public.mini_preparation_formula_variants
    ADD COLUMN additional_material_ids text[] NOT NULL DEFAULT '{}';

GRANT UPDATE (additional_material_ids) ON public.mini_preparation_formula_variants TO mini_rs_erp;

-- A responsibility change must also refresh recipes shared with that material.
CREATE OR REPLACE FUNCTION public.mini_notify_preparation_formula_dependencies(
    products text[], materials text[], target_owner text
) RETURNS void
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM pg_notify('mini_preparation_formula_live', jsonb_build_array(owner_ref, product_code)::text)
    FROM (
        SELECT v.owner_ref,v.product_code
        FROM public.mini_preparation_formula_variants v
        WHERE v.catalog_source_id IS NULL
          AND (v.product_code=ANY(products)
               OR ((lower(v.material_id)=ANY(materials) OR v.additional_material_ids && materials)
                   AND (target_owner IS NULL OR v.owner_ref=target_owner)))
        UNION
        SELECT root.owner_ref,root.product_code
        FROM public.mini_preparation_order_formula_selections chosen
        JOIN public.mini_preparation_formula_variants selected ON selected.id=chosen.variant_id
        JOIN public.mini_preparation_formula_variants root ON root.id=COALESCE(selected.catalog_source_id,selected.id)
        WHERE chosen.product_code=ANY(products)
           OR (lower(chosen.material_id)=ANY(materials) AND (target_owner IS NULL OR chosen.owner_ref=target_owner))
    ) AS affected;
END;
$$;
