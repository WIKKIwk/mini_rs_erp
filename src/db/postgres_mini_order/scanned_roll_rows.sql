SELECT COALESCE(NULLIF(btrim(s.item_code), ''), a.item_code, ''),
       COALESCE(NULLIF(btrim(s.item_name), ''), a.payload_json->>'item_name', ''),
       s.micron::double precision
FROM unnest($1::text[]) AS scanned(barcode)
-- Keep both kinds of stored barcode, including collisions after trimming.
LEFT JOIN mini_raw_material_stock s
  ON (s.barcode = btrim(s.barcode) AND lower(s.barcode) = scanned.barcode)
  OR (s.barcode <> btrim(s.barcode) AND lower(btrim(s.barcode)) = scanned.barcode)
LEFT JOIN mini_raw_material_assignments a
  ON lower(btrim(a.barcode)) = scanned.barcode AND a.order_id = $2
