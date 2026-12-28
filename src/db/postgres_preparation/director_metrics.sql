
-- Resolve a production event against memberships in effect when it was recorded.
, section_versions AS MATERIALIZED (
    SELECT section_id, changed_at,
        lead(changed_at) OVER (PARTITION BY section_id ORDER BY revision) AS until_at,
        snapshot
    FROM mini_production_section_history
), output AS (
    SELECT 'output' kind,b.batch_id id,b.production_completed_at stamp,b.order_id,b.apparatus machine,
        coalesce((SELECT a.worker_id FROM mini_worker_identity_aliases a
            WHERE (NOT $4::boolean OR b.worker_role <> 'rezka_master') AND b.worker_ref ~ '^[+0-9() .-]+$' AND a.alias_type='phone'
            AND a.alias_key=regexp_replace(b.worker_ref,'[^0-9]','','g')
            AND b.created_at>=a.valid_from AND (b.created_at<a.valid_to OR a.valid_to IS NULL)
            ORDER BY a.valid_from DESC LIMIT 1),b.worker_ref) person_id,
        b.worker_display_name person,b.label_item_name item,b.net_kg kg,b.meters meters,'qadoq' area,NULL::text AS master_ref,NULL::text AS material_id,
        b.canonical_apparatus_id AS apparatus_id,
        CASE WHEN $4::boolean THEN jsonb_build_object(
            'person_role',CASE WHEN b.worker_role='rezka_master' THEN b.worker_role ELSE 'worker' END,
            'started_at',b.production_started_at,
            'gross_kg',b.gross,'bobina_kg',b.bobina_kg,'action',b.action) END AS staff_fields
    FROM quantities b
    UNION ALL
    SELECT 'waste',w.id,w.created_at,w.order_id,w.apparatus_id,w.actor_ref,w.actor_display_name,
        w.reason,w.accounting_units::numeric/1000000,NULL,'qadoq',NULL,NULL,NULL,
        jsonb_strip_nulls(jsonb_build_object('waste_kind',w.waste_kind)) ||
        CASE WHEN $4 THEN jsonb_build_object(
            'person_role',CASE WHEN w.actor_role IN ('aparatchi','worker','tayyorlov_ishchisi') THEN 'worker' ELSE w.actor_role END,
            'apparatus_id',w.apparatus_id,'machine',coalesce(a.name,w.apparatus_id)) ELSE '{}'::jsonb END
    FROM mini_waste_accounting w
    LEFT JOIN mini_apparatus a ON $4 AND a.id=w.apparatus_id
    WHERE w.accounting_units>0 AND w.created_at>=$1::text::timestamptz
        AND w.created_at<$2::text::timestamptz AND coalesce(w.order_id,'') NOT LIKE 'training-%'
        AND coalesce(w.order_id,'') NOT LIKE 'demo-%'
    UNION ALL
    SELECT 'output',r.name,e.occurred_at,e.order_id,e.warehouse,u.id,u.name,e.item_name,
        e.qty_delta,coalesce(nullif(e.payload_json->>'length_m','')::numeric,r.length_m),coalesce(c.data->>'area','unassigned'),u.id,
        coalesce(e.payload_json#>>'{preparation_formula,material_id}',
            r.payload_json#>>'{order_assignment,preparation_formula,material_id}',
            r.payload_json#>>'{order_assignment,material_id}'),
        -- Receipt warehouse and destination assignment do not identify the producing machine.
        NULL,
        -- Keep section ownership on the master, but credit the actual roll producer.
        CASE WHEN $4 THEN jsonb_build_object(
            'person_id',coalesce(nullif(r.payload_json->>'produced_by_ref',''),u.id),
            'person_role',CASE WHEN nullif(r.payload_json->>'produced_by_ref','') IS NULL THEN u.role ELSE 'worker' END,
            'barcode',r.barcode,'job_id',r.payload_json->>'cutting_job_id',
            'person',CASE WHEN nullif(r.payload_json->>'produced_by_ref','') IS NULL THEN coalesce(c.data->>'name',u.name)
                          ELSE r.payload_json->>'produced_by_name' END) END
    FROM mini_gscale_receipts r JOIN LATERAL (
        SELECT * FROM mini_raw_material_events ev WHERE ev.barcode_key=lower(r.barcode)
            AND ev.event_type='receipt_posted' AND ev.source_type='gscale_receipt'
        ORDER BY ev.occurred_at,ev.event_id LIMIT 1
    ) e ON true
    JOIN mini_system_users u ON u.role='tayyorlov_masteri' AND u.id=r.payload_json->>'actor_ref'
    LEFT JOIN mini_people_cards c ON c.role=u.role AND c.person_id=u.id
    WHERE e.event_type='receipt_posted' AND e.occurred_at>=$1::text::timestamptz AND e.occurred_at<$2::text::timestamptz
        AND r.status='submitted' AND r.payload_json->>'actor_role'=u.role
        AND NOT (r.payload_json ? 'opening_wip' OR r.payload_json ? 'stock_soft_deleted')
        AND lower(e.uom)='kg'
    UNION ALL
    SELECT v.kind,s.id,s.created_at,s.response_json->>'order_id',
        coalesce(s.response_json->>'apparatus',s.response_json->>'warehouse'),s.owner_ref,
        coalesce(c.data->>'name',w.name,u.name),v.label,v.qty,NULL,coalesce(c.data->>'area','unassigned'),
        CASE WHEN s.owner_role='tayyorlov_masteri' THEN s.owner_ref END, s.response_json->>'material_id',
        CASE WHEN s.response_json ? 'cut_mode' THEN s.response_json->>'apparatus' END,
        CASE WHEN $4 THEN jsonb_build_object(
            'person_role',CASE WHEN s.worker_owner_ref IS NOT NULL THEN 'worker' ELSE s.owner_role END,
            'apparatus_id',CASE WHEN s.response_json ? 'cut_mode' OR s.response_json->>'apparatus' LIKE 'preparation:%'
                THEN s.response_json->>'apparatus' END,
            'started_at',s.response_json->>'started_at',
            'rolls',CASE WHEN v.kind='output' THEN (
                SELECT jsonb_agg(jsonb_build_object('barcode',o->>'barcode','kg',o->>'kg','meters',o->>'length_m',
                    'order_id',o->>'order_id','item',o->>'item_name','gross_kg',o->>'gross_kg','bobina_kg',o->>'bobina_kg') ORDER BY idx)
                FROM jsonb_array_elements(CASE WHEN jsonb_typeof(s.response_json->'outputs')='array'
                    THEN s.response_json->'outputs' ELSE '[]'::jsonb END) WITH ORDINALITY rolls(o,idx)
            ) END) END
    FROM mini_raw_material_splits s
    CROSS JOIN LATERAL (VALUES ('output','Rezka',s.output_kg),('waste','Rezka chiqindisi',s.waste_kg)) v(kind,label,qty)
    LEFT JOIN mini_workers w ON w.id=s.worker_owner_ref
    LEFT JOIN mini_system_users u ON u.id=s.system_owner_ref
    LEFT JOIN mini_people_cards c ON c.person_id=s.owner_ref AND c.role=CASE
        WHEN s.worker_owner_ref IS NOT NULL THEN 'worker' ELSE s.owner_role END
    WHERE v.qty>0 AND s.created_at>=$1::text::timestamptz AND s.created_at<$2::text::timestamptz
)
SELECT (to_jsonb(o) - 'master_ref' - 'material_id' - 'staff_fields') ||
    coalesce(o.staff_fields,'{}'::jsonb) ||
    jsonb_build_object('area', CASE WHEN o.master_ref IS NULL THEN o.area
        ELSE coalesce(matched.section_id,'unassigned') END)
FROM output o
LEFT JOIN LATERAL (
    SELECT min(v.section_id) AS section_id
    FROM section_versions v
    WHERE o.master_ref IS NOT NULL AND v.changed_at <= o.stamp
      AND (v.until_at IS NULL OR o.stamp < v.until_at)
      AND v.snapshot->>'archived'='false'
      AND (v.snapshot->'masters') ? o.master_ref
      AND (nullif(o.material_id,'') IS NULL OR (v.snapshot->'materials') ? o.material_id)
    HAVING count(*)=1
) matched ON true
ORDER BY o.stamp DESC,o.id
