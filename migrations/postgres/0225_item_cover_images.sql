ALTER TABLE mini_items
    ADD COLUMN cover_image_id text NOT NULL DEFAULT '',
    ADD COLUMN cover_image_order_id text NOT NULL DEFAULT '';

CREATE INDEX mini_quick_order_images_image_id_idx ON mini_quick_order_images (image_id);

-- Older clients can still use the source order while it serves the cover.
CREATE FUNCTION mini_legacy_cover_order_id(source_order text, cover text) RETURNS text
LANGUAGE sql STABLE AS $$
    SELECT coalesce((
        SELECT m.id FROM mini_production_maps m
        WHERE m.id = source_order
          AND coalesce(nullif(btrim(m.map_json->>'image_id'), ''), cover) = cover
    ), '')
$$;

-- A code that was reused by a new item must not claim older order pictures.
-- For older maps without a direct image link, only consider templates with
-- the same item code and an exact order link or one unambiguous photo.
WITH candidates AS (
    SELECT i.code, m.id AS order_id, m.updated_at,
           coalesce(nullif(btrim(m.map_json->>'image_id'), ''), legacy.image_id) AS image_id,
           nullif(btrim(m.map_json->>'image_id'), '') IS NOT NULL AS direct
    FROM mini_items i
    JOIN mini_production_maps m ON m.product_code = i.code AND m.created_at >= i.created_at
    LEFT JOIN LATERAL (
        WITH ranked AS (
            SELECT nullif(btrim(t.payload_json->>'image_id'), '') AS image_id,
                   CASE
                     WHEN btrim(t.payload_json->>'source_map_id') = m.id THEN 0
                     WHEN btrim(t.payload_json->>'source_map_id') = 'template-' || m.id THEN 1
                     WHEN (btrim(m.order_number) <> '' AND btrim(m.order_number) IN
                             (btrim(t.code), btrim(t.payload_json->>'order_number')))
                       OR (btrim(m.code) <> '' AND btrim(m.code) IN
                             (btrim(t.code), btrim(t.payload_json->>'order_number'))) THEN 2
                     WHEN coalesce(m.width_mm, 0) <= 0
                       OR coalesce(t.payload_json->'width_mm', 'null'::jsonb) IN ('null', '0')
                       OR abs(m.width_mm - CASE WHEN jsonb_typeof(t.payload_json->'width_mm') = 'number'
                                   THEN (t.payload_json->>'width_mm')::numeric END) <= 0.5 THEN 3
                   END AS priority
            FROM mini_quick_order_templates t
            WHERE t.item_code = i.code AND t.saved_at >= i.created_at
              AND coalesce(t.payload_json->'products', '[]'::jsonb) = '[]'::jsonb
              AND coalesce(t.payload_json->'combo', 'null'::jsonb) = 'null'::jsonb
        )
        SELECT min(image_id) AS image_id
        FROM ranked
        WHERE priority = (SELECT min(priority) FROM ranked)
        HAVING count(DISTINCT image_id) = 1
    ) legacy ON nullif(btrim(m.map_json->>'image_id'), '') IS NULL
    WHERE lower(btrim(i.item_group)) <> 'kombo'
      AND m.id NOT LIKE 'training-%'
      AND coalesce(m.map_json->'products', '[]'::jsonb) = '[]'::jsonb
      AND coalesce(m.map_json->'combo', 'null'::jsonb) = 'null'::jsonb
), covers AS (
    SELECT DISTINCT ON (c.code) c.code, c.order_id, c.image_id
    FROM candidates c
    WHERE EXISTS (SELECT 1 FROM mini_quick_order_images p WHERE p.image_id = c.image_id)
    ORDER BY c.code, c.direct DESC, c.updated_at DESC, c.order_id DESC
)
UPDATE mini_items i
SET cover_image_id = covers.image_id, cover_image_order_id = covers.order_id
FROM covers WHERE covers.code = i.code;

CREATE FUNCTION mini_capture_item_cover_image() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    photo text := nullif(btrim(NEW.map_json->>'image_id'), '');
BEGIN
    IF photo IS NULL OR NEW.id LIKE 'template-%' OR NEW.id LIKE 'training-%'
       OR coalesce(NEW.map_json->'products', '[]'::jsonb) <> '[]'::jsonb
       OR coalesce(NEW.map_json->'combo', 'null'::jsonb) <> 'null'::jsonb THEN
        RETURN NEW;
    END IF;
    IF TG_OP = 'UPDATE' THEN
        IF photo IS NOT DISTINCT FROM nullif(btrim(OLD.map_json->>'image_id'), '') THEN
            RETURN NEW;
        END IF;
    END IF;
    UPDATE mini_items i
    SET cover_image_id = photo, cover_image_order_id = NEW.id
    WHERE i.code = NEW.product_code AND i.created_at <= NEW.created_at
      AND lower(btrim(i.item_group)) <> 'kombo'
      AND i.cover_image_id IS DISTINCT FROM photo
      AND EXISTS (SELECT 1 FROM mini_quick_order_images p WHERE p.image_id = photo);
    RETURN NEW;
END;
$$;

CREATE TRIGGER mini_capture_item_cover_image
AFTER INSERT OR UPDATE OF map_json ON mini_production_maps
FOR EACH ROW EXECUTE FUNCTION mini_capture_item_cover_image();
