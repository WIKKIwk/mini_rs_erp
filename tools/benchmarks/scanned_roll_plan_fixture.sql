-- Single-use fixture for an isolated, fully migrated database.
INSERT INTO mini_orders (id, code, order_number, product_name, calculation_json)
SELECT 'bench-' || kind, 'BENCH-' || kind, seq::text, 'Film',
       jsonb_build_object('kg',100,'frame_product_size_mm',400,'frame_count',1,
           'item_code','film','product','Film','layers', jsonb_build_array(
               jsonb_build_object('material_id','builtin-opp','material','OPP','micron','18')
               || CASE WHEN kind = 'plain' THEN '{}'::jsonb ELSE
                   '{"alternatives":[{"material_id":"builtin-pet","material":"PET","micron":12}]}'::jsonb END))
FROM unnest(ARRAY['progress','plain','unknown','same','change']) WITH ORDINALITY AS f(kind,seq);

INSERT INTO mini_production_maps (id,order_id,product_code,title,code,order_number,map_json)
SELECT id,id,'film','Film',code,order_number,
       jsonb_build_object('id',id,'product_code','film','title','Film','order_kg',100,
                          'code',code,'order_number',order_number)
FROM mini_orders WHERE id IN ('bench-progress','bench-plain','bench-unknown','bench-same','bench-change');

INSERT INTO mini_raw_material_stock (id,warehouse,item_code,item_name,barcode,qty,micron)
VALUES ('bench-opp','bench','OPP','OPP','roll-opp',10,18),
       ('bench-pet','bench','PET','PET','roll-pet',10,12);

INSERT INTO mini_progress_batches (batch_id,session_id,apparatus,canonical_apparatus_id,order_id,
    action,status,produced_qty,uom,qr_payload,label_item_code,label_item_name)
VALUES ('bench-progress','bench-session','apparatus:default:bosma_7','apparatus:default:bosma_7',
    'bench-progress','complete','completed',1,'m','bench-progress','film','Film');
