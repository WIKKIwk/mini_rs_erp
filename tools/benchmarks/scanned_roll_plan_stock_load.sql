-- Run with psql after scanned_roll_plan_bench prepare, on a fresh benchmark database.
\set ON_ERROR_STOP on
BEGIN;
DO $$
BEGIN
    IF current_database() NOT LIKE 'roll\_bench%' THEN
        RAISE EXCEPTION 'Expected a disposable roll_bench database';
    END IF;
END $$;

INSERT INTO mini_orders(id, code, order_number, product_name)
SELECT 'load-' || i, 'LOAD-' || i, (10000 + i)::text, 'Film'
FROM generate_series(0, 1250) g(i);

INSERT INTO mini_production_maps(id, order_id, product_code, title, code, order_number, map_json)
SELECT id, id, 'film', 'Film', code, order_number,
       jsonb_build_object('id', id, 'code', code, 'order_number', order_number,
                          'product_code', 'film', 'title', 'Film')
FROM mini_orders WHERE id LIKE 'load-%';

INSERT INTO mini_raw_material_stock(id, warehouse, item_code, item_name, barcode, qty, micron)
SELECT 'r-' || i, 'bench', 'PET', 'PET', 'ROLL-' || lpad(i::text, 7, '0'), 10, 12
FROM generate_series(1, 100000) g(i);

INSERT INTO mini_raw_material_assignments(barcode, order_id, apparatus, canonical_apparatus_id,
                                          item_code, item_group)
SELECT 'ROLL-' || lpad(i::text, 7, '0'),
       CASE WHEN i <= 5000 THEN 'load-0' ELSE 'load-' || (1 + ((i - 5001) % 1250)) END,
       'Bosma', 'apparatus:default:bosma_7', 'PET', 'roll'
FROM generate_series(1, 30000) g(i);
COMMIT;
VACUUM ANALYZE mini_raw_material_stock;
VACUUM ANALYZE mini_raw_material_assignments;
