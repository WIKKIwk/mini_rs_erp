-- Keep lookup links current while preserving the original order calculation.
ALTER TABLE mini_orders ADD COLUMN reuse_item_code text
    REFERENCES mini_items(code) ON UPDATE CASCADE ON DELETE SET NULL;
ALTER TABLE mini_quick_order_templates ADD COLUMN reuse_item_code text
    REFERENCES mini_items(code) ON UPDATE CASCADE ON DELETE SET NULL;

UPDATE mini_quick_order_templates t SET reuse_item_code = i.code
FROM mini_items i
WHERE t.item_code = i.code AND t.saved_at >= i.created_at
  AND btrim(t.payload_json->>'item_code') = i.code
  AND coalesce(t.payload_json->'products', '[]'::jsonb) = '[]'::jsonb
  AND coalesce(t.payload_json->'combo', 'null'::jsonb) = 'null'::jsonb;

UPDATE mini_orders o SET reuse_item_code = i.code
FROM mini_production_maps m, mini_items i
WHERE m.id = o.id AND o.product_code = i.code AND m.product_code = i.code
  AND o.created_at >= i.created_at AND m.created_at >= i.created_at
  AND btrim(o.calculation_json->>'item_code') = i.code
  AND o.calculation_json->>'source_map_id' = o.id
  AND btrim(o.order_number) <> '' AND m.order_number = o.order_number
  AND o.calculation_json->>'order_number' = o.order_number
  AND coalesce(o.calculation_json->'products', '[]'::jsonb) = '[]'::jsonb
  AND coalesce(o.calculation_json->'combo', 'null'::jsonb) = 'null'::jsonb;

CREATE INDEX mini_orders_reuse_item_idx ON mini_orders (reuse_item_code, created_at DESC, id);
CREATE INDEX mini_quick_templates_reuse_item_idx ON mini_quick_order_templates (reuse_item_code, saved_at DESC, id);

CREATE FUNCTION mini_link_quick_template_reuse_item() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF coalesce(NEW.payload_json->'products', '[]'::jsonb) <> '[]'::jsonb
        OR coalesce(NEW.payload_json->'combo', 'null'::jsonb) <> 'null'::jsonb THEN
        NEW.reuse_item_code := NULL;
        RETURN NEW;
    END IF;
    IF TG_OP = 'UPDATE' THEN
        -- Saving a former template again cannot adopt the reused code of a new item.
        IF OLD.item_code = NEW.item_code
            AND coalesce(OLD.payload_json->'products', '[]'::jsonb) = '[]'::jsonb THEN
            RETURN NEW;
        END IF;
    END IF;
    SELECT i.code INTO NEW.reuse_item_code FROM mini_items i
    WHERE i.code = NEW.item_code AND i.created_at <= NEW.saved_at;
    RETURN NEW;
END;
$$;

CREATE TRIGGER mini_link_quick_template_reuse_item
BEFORE INSERT OR UPDATE OF item_code, payload_json ON mini_quick_order_templates
FOR EACH ROW EXECUTE FUNCTION mini_link_quick_template_reuse_item();

CREATE FUNCTION mini_link_order_reuse_item() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    snapshot_sku text := nullif(btrim(NEW.calculation_json->>'item_code'), '');
    product_changed boolean := false;
BEGIN
    IF snapshot_sku IS NULL
        OR coalesce(NEW.calculation_json->'products', '[]'::jsonb) <> '[]'::jsonb
        OR coalesce(NEW.calculation_json->'combo', 'null'::jsonb) <> 'null'::jsonb THEN
        NEW.reuse_item_code := NULL;
        RETURN NEW;
    END IF;
    IF TG_OP = 'UPDATE' AND OLD.calculation_json IS NOT NULL THEN
        IF snapshot_sku = btrim(OLD.calculation_json->>'item_code')
            AND coalesce(OLD.calculation_json->'products', '[]'::jsonb) = '[]'::jsonb THEN
            RETURN NEW;
        END IF;
        product_changed := true;
    END IF;
    SELECT i.code INTO NEW.reuse_item_code FROM mini_items i
    WHERE i.code = snapshot_sku
      AND (product_changed OR (NEW.product_code = i.code AND i.created_at <= NEW.created_at));
    RETURN NEW;
END;
$$;

CREATE TRIGGER mini_link_order_reuse_item
BEFORE INSERT OR UPDATE OF calculation_json ON mini_orders
FOR EACH ROW EXECUTE FUNCTION mini_link_order_reuse_item();
