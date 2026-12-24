WITH molds AS (
    SELECT DISTINCT ON (lower(trim(qolip_code))) * FROM (
        SELECT qolip_code,item_code,item_name,size,1 priority FROM mini_qolip_product_specs
        UNION ALL SELECT qolip_code,item_code,item_name,size,2 FROM mini_qolip_locations
        UNION ALL SELECT qolip_code,item_code,item_name,size,3 FROM mini_qolip_checkouts WHERE status='open'
    ) src WHERE trim(qolip_code)<>'' ORDER BY lower(trim(qolip_code)),priority,item_code
), customers AS (
    SELECT lower(i.item_code) item, jsonb_agg(jsonb_build_object('ref',c.ref,'name',c.name) ORDER BY c.name) clients
    FROM mini_customer_items i JOIN mini_customers c ON c.ref=i.customer_ref GROUP BY lower(i.item_code)
), recent AS (
    SELECT DISTINCT ON (c.qolip_code_key) c.qolip_code_key,c.production_completed_at,b.order_id,b.apparatus
    FROM mini_qolip_mileage_contributions c JOIN mini_progress_batches b USING(batch_id)
    WHERE b.order_id NOT LIKE 'training-%' AND b.order_id NOT LIKE 'demo-%'
    ORDER BY c.qolip_code_key,c.production_completed_at DESC,c.batch_id
), cells AS (
    SELECT lower(trim(qolip_code)) code,string_agg(DISTINCT concat_ws(' · ',warehouse,block,location_label),', ') address
    FROM mini_qolip_locations GROUP BY 1
)
SELECT jsonb_build_object('code',m.qolip_code,'item',m.item_name,'size',m.size,'clients',c.clients,
    'last_used',r.production_completed_at,'order',r.order_id,'machine',r.apparatus,'address',l.address)
FROM molds m LEFT JOIN customers c ON c.item=lower(m.item_code)
LEFT JOIN recent r ON r.qolip_code_key=lower(trim(m.qolip_code))
LEFT JOIN cells l ON l.code=lower(trim(m.qolip_code)) ORDER BY m.qolip_code
