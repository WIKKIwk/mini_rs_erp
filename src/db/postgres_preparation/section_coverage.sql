-- The selected master's spendable stock, within the Director workspace.
-- Resolve each lot and movement once, before joining their totals.
WITH membership AS (
    SELECT CASE WHEN count(*) = 1 THEN min(id) END AS sole_section
    FROM mini_production_sections WHERE NOT archived AND masters ? $1
    HAVING bool_or(id = $2)
), versions AS MATERIALIZED (
    SELECT section_id, changed_at, snapshot,
           lead(changed_at) OVER (PARTITION BY section_id ORDER BY revision) AS until_at
    FROM mini_production_section_history
), lots AS (
    SELECT s.item_code, s.warehouse, s.qty,
           CASE WHEN s.payload_json ? 'preparation_section_id'
                THEN s.payload_json->>'preparation_section_id'
                -- Legacy lots may predate the first section. Never move an
                -- identified lot to a new section after a master is reassigned.
                ELSE (SELECT CASE WHEN count(*)=0 THEN membership.sole_section
                                  WHEN count(*)=1 THEN min(v.section_id) END
                      FROM versions v WHERE v.changed_at <= s.created_at
                        AND (v.until_at IS NULL OR s.created_at < v.until_at)
                        AND v.snapshot->>'archived'='false' AND (v.snapshot->'masters') ? $1)
                END AS section_id
    FROM mini_raw_material_stock s
    JOIN mini_preparation_materials m ON m.item_code=s.item_code AND m.owner_ref=$1
    LEFT JOIN mini_preparation_receipts r ON r.stock_id=s.id
    CROSS JOIN membership
    WHERE s.warehouse=ANY($3) AND lower(s.uom)='kg' AND s.qty>0
      AND {available} AND {preparation_lot}
), stock AS (
    SELECT item_code,warehouse, sum(qty) FILTER (WHERE section_id=$2) AS kg,
           bool_or(section_id IS NULL) AS shared
    FROM lots GROUP BY item_code,warehouse
), movements AS (
    SELECT e.qty_delta, original.item_code, coalesce(w.name,original.warehouse) AS warehouse,
           CASE WHEN original.payload_json ? 'preparation_section_id'
                THEN original.payload_json->>'preparation_section_id'
                ELSE (
                    SELECT min(v.section_id) FROM versions v
                    WHERE v.changed_at <= original.occurred_at
                      AND (v.until_at IS NULL OR original.occurred_at < v.until_at)
                      AND v.snapshot->>'archived'='false' AND (v.snapshot->'masters') ? $1
                    HAVING count(*)=1
                ) END AS section_id
    FROM mini_raw_material_events e
    JOIN mini_raw_material_events original
      ON original.event_id=coalesce(e.payload_json->>'reversed_event_id',e.event_id)
    LEFT JOIN mini_preparation_warehouse_history_names link ON link.operation_id=original.source_id
    LEFT JOIN mini_warehouses w ON w.id=link.warehouse_id
    CROSS JOIN membership
    WHERE e.occurred_at >= now()-interval '30 days' AND e.occurred_at < now()
      AND e.event_type IN ('consumption_posted','consumption_reversed')
      AND original.owner_role='tayyorlov_masteri' AND original.owner_ref=$1
      AND original.payload_json->>'source'='preparation' AND lower(e.uom)='kg'
), usage30 AS (
    SELECT item_code,lower(warehouse) AS warehouse_key,
           -sum(qty_delta) FILTER (WHERE section_id=$2) AS used,
           bool_or(section_id IS NULL) AS unassigned
    FROM movements GROUP BY item_code,lower(warehouse)
)
SELECT s.item_code, jsonb_agg(jsonb_build_object(
    'warehouse',s.warehouse,'kg',coalesce(s.kg,0),'shared',s.shared,
    'used_30',u.used,'usage_unassigned',coalesce(u.unassigned,false)) ORDER BY s.warehouse)
FROM stock s LEFT JOIN usage30 u ON u.item_code=s.item_code AND u.warehouse_key=lower(s.warehouse)
GROUP BY s.item_code
