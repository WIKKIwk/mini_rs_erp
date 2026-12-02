CREATE EXTENSION IF NOT EXISTS pg_stat_statements;
INSERT INTO mini_item_groups(name,parent_item_group) VALUES ('Rulon','All Item Groups') ON CONFLICT DO NOTHING;
INSERT INTO mini_items(code,name,item_group) VALUES ('ROLL-765','Roll','Rulon') ON CONFLICT DO NOTHING;
INSERT INTO mini_factory_locations(id,name) VALUES ('bench-state','Benchmark state');
INSERT INTO mini_factory_location_apparatus_links(location_id,apparatus_id)
  VALUES ('bench-state','apparatus:default:bosma_7');
INSERT INTO mini_inventory_locations(id,kind,name,factory_location_id)
  VALUES ('bench-inventory','state','Benchmark state','bench-state') ON CONFLICT DO NOTHING;
INSERT INTO mini_orders(id,code,order_number,product_name) VALUES ('background','BENCH-OTHER','0572','Other');
INSERT INTO mini_production_maps(id,order_id,product_code,title,code,order_number,map_json)
VALUES ('background','background','other','Other','BENCH-OTHER','0572',
        '{"id":"background","product_code":"other","title":"Other","order_kg":1}');
INSERT INTO mini_orders(id,code,order_number,product_name)
VALUES ('zakaz-test','BENCH-SCAN','0571','Scan benchmark') ON CONFLICT (id) DO NOTHING;
UPDATE mini_production_maps SET order_id='zakaz-test' WHERE id='zakaz-test';
