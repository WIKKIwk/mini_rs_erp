SET LOCAL lock_timeout = '5s';

ALTER TABLE public.mini_preparation_formula_variants
    ADD COLUMN archived_at TIMESTAMPTZ;
GRANT UPDATE (archived_at, is_default), DELETE ON public.mini_preparation_formula_variants TO mini_rs_erp;

-- An archived recipe keeps its original name, code and order references.
DROP INDEX public.mini_preparation_variant_name;
CREATE UNIQUE INDEX mini_preparation_variant_name
    ON public.mini_preparation_formula_variants(owner_ref, product_code, material_id, lower(name))
    WHERE archived_at IS NULL;

-- Reuse keys are deterministic. A fresh copy can replace an archived one.
DROP INDEX public.mini_preparation_variant_request;
CREATE UNIQUE INDEX mini_preparation_variant_request
    ON public.mini_preparation_formula_variants(owner_ref, request_id)
    WHERE request_id IS NOT NULL AND (archived_at IS NULL OR request_id NOT LIKE 'reuse:%');

-- Catalog edits also create revisions. Remove those only with their parent.
-- Order selections retain their restrictive foreign keys to both tables.
ALTER TABLE public.mini_preparation_formula_revisions
    DROP CONSTRAINT mini_preparation_formula_revisions_variant_id_fkey,
    ADD FOREIGN KEY (variant_id) REFERENCES public.mini_preparation_formula_variants(id) ON DELETE CASCADE;
