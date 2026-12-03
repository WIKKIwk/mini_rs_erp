ALTER TABLE public.mini_preparation_materials
ADD COLUMN warehouse_version uuid NOT NULL DEFAULT gen_random_uuid();

CREATE TABLE public.mini_material_warehouse_receipts (
    owner_ref text NOT NULL,
    request_id text NOT NULL,
    request_body jsonb NOT NULL,
    response jsonb NOT NULL,
    PRIMARY KEY (owner_ref, request_id)
);
REVOKE ALL ON public.mini_material_warehouse_receipts FROM mini_rs_erp;
GRANT SELECT, INSERT ON public.mini_material_warehouse_receipts TO mini_rs_erp;

CREATE FUNCTION mini_refresh_material_warehouse_version() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_TABLE_NAME = 'mini_preparation_materials' THEN
        NEW.warehouse_version := gen_random_uuid();
        RETURN NEW;
    ELSIF TG_TABLE_NAME = 'mini_warehouses' THEN
        UPDATE public.mini_preparation_materials m SET warehouse_version = gen_random_uuid()
        WHERE m.warehouse_name = OLD.name OR EXISTS (
            SELECT FROM public.mini_preparation_material_warehouse_scopes s
            WHERE s.item_code=m.item_code AND s.warehouse_id=NEW.id AND s.active);
    ELSIF TG_OP = 'TRUNCATE' THEN
        UPDATE public.mini_preparation_materials SET warehouse_version = gen_random_uuid();
    ELSE
        IF TG_OP <> 'INSERT' THEN
            UPDATE public.mini_preparation_materials SET warehouse_version = gen_random_uuid()
            WHERE item_code=OLD.item_code;
        END IF;
        IF TG_OP = 'INSERT' OR (TG_OP = 'UPDATE' AND OLD.item_code <> NEW.item_code) THEN
            UPDATE public.mini_preparation_materials SET warehouse_version = gen_random_uuid()
            WHERE item_code=NEW.item_code;
        END IF;
    END IF;
    RETURN NULL;
END $$;

CREATE TRIGGER mini_material_primary_warehouse_version BEFORE UPDATE OF warehouse_name
ON mini_preparation_materials FOR EACH ROW WHEN (OLD.warehouse_name IS DISTINCT FROM NEW.warehouse_name)
EXECUTE FUNCTION mini_refresh_material_warehouse_version();
CREATE TRIGGER mini_material_scope_version AFTER INSERT OR DELETE OR UPDATE OF item_code, warehouse_id, active, scope_kind, created_by_role, created_by_ref
ON mini_preparation_material_warehouse_scopes FOR EACH ROW EXECUTE FUNCTION mini_refresh_material_warehouse_version();
CREATE TRIGGER mini_material_scope_reset AFTER TRUNCATE ON mini_preparation_material_warehouse_scopes
FOR EACH STATEMENT EXECUTE FUNCTION mini_refresh_material_warehouse_version();
CREATE TRIGGER mini_warehouse_name_version AFTER UPDATE OF name ON mini_warehouses
FOR EACH ROW WHEN (OLD.name IS DISTINCT FROM NEW.name) EXECUTE FUNCTION mini_refresh_material_warehouse_version();
REVOKE EXECUTE ON FUNCTION public.mini_refresh_material_warehouse_version() FROM PUBLIC, mini_rs_erp;
