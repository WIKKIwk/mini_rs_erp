, report_window AS (
    SELECT $1::text::timestamptz AS lo, least($2::text::timestamptz, $3::text::timestamptz) AS hi
), transitions AS (
    SELECT e.order_id AS oid, e.stage_node_id AS node, e.canonical_apparatus_id AS machine,
           e.event_id, e.action, e.from_state, e.to_state AS state, e.created_at AS at_time, e.actor_role AS role,
           coalesce((SELECT a.worker_id FROM mini_worker_identity_aliases a
               WHERE e.actor_ref ~ '^[+0-9() .-]+$' AND a.alias_type='phone'
                 AND a.alias_key=regexp_replace(e.actor_ref,'[^0-9]','','g')
                 AND e.created_at>=a.valid_from AND (e.created_at<a.valid_to OR a.valid_to IS NULL)
               ORDER BY a.valid_from DESC LIMIT 1),e.actor_ref) AS worker, e.actor_display_name AS person,
           coalesce(e.payload_json->>'description', e.payload_json->>'issue_note') AS note,
           lead(e.created_at) OVER (PARTITION BY e.order_id,e.stage_node_id,e.canonical_apparatus_id
                                    ORDER BY e.created_at,e.id) AS next_at
    FROM mini_queue_action_events e, report_window w
    WHERE (cardinality($4::text[])=0 OR e.order_id=ANY($4)) AND e.created_at < w.hi AND e.order_id NOT LIKE 'training-%' AND e.order_id NOT LIKE 'demo-%'
), events AS (
    SELECT t.*, greatest(t.at_time,w.lo) AS since, least(t.next_at,w.hi) AS until,
           t.at_time < w.lo AS carried
    FROM transitions t, report_window w
    WHERE t.at_time >= w.lo OR (t.state IN ('in_progress','paused','frozen')
           AND coalesce(t.next_at,w.hi)>w.lo)
), pallet_moves AS (
    SELECT i.id AS movement_id,i.progress_batch_id,i.paddon_id,e.kind,e.at_time,e.person
    FROM mini_paddon_items i
    CROSS JOIN LATERAL (VALUES
        ('Joylandi',i.added_at,i.added_by_display_name),
        ('Olindi',i.removed_at,i.removed_by_display_name)
    ) e(kind,at_time,person), report_window w
    WHERE e.at_time>=w.lo AND e.at_time<w.hi
), producers AS (
    SELECT b.batch_id,coalesce(nullif(b.payload_json->>'stage_node_id',''),s.stage_node_id) AS node,
           coalesce((SELECT a.worker_id FROM mini_worker_identity_aliases a
               WHERE b.worker_ref ~ '^[+0-9() .-]+$' AND a.alias_type='phone'
                 AND a.alias_key=regexp_replace(b.worker_ref,'[^0-9]','','g')
                 AND b.created_at>=a.valid_from AND (b.created_at<a.valid_to OR a.valid_to IS NULL)
               ORDER BY a.valid_from DESC LIMIT 1),b.worker_ref) AS worker
    FROM mini_progress_batches b LEFT JOIN mini_order_run_sessions s USING(session_id)
    WHERE (cardinality($4::text[])=0 OR b.order_id=ANY($4)) AND b.batch_id IN (
        SELECT progress_batch_id FROM pallet_moves UNION
        SELECT batch_id FROM quantities
        UNION SELECT progress_batch_id FROM mini_paddon_receipt_lines,report_window w WHERE accepted_at>=w.lo AND accepted_at<w.hi
        UNION SELECT batch_id FROM mini_progress_batch_corrections,report_window w WHERE created_at>=w.lo AND created_at<w.hi
        UNION SELECT batch_id FROM mini_qolip_mileage_contributions,report_window w WHERE production_completed_at>=w.lo AND production_completed_at<w.hi
    )
), batches AS (
    SELECT b.order_id AS oid, b.batch_id AS batch, b.session_id AS session,
           p.node, b.action,b.status,b.revision,b.label_item_name AS item_name,
           b.payload_json#>>'{production_timing_source,completion}' AS timing,
           b.payload_json->'include_bobina_in_net' AS with_tare,
           b.payload_json->'source_input_links' AS inputs,
           b.canonical_apparatus_id AS machine, p.worker, b.worker_display_name AS person,
           b.worker_role AS role, b.production_started_at AS started, b.production_completed_at AS finished,
           b.meters, b.gross, b.bobina_kg AS tare, b.net_kg AS net, b.diameter,
           b.label_item_code AS item, b.qr_payload AS qr, b.wip_status AS wip,
           b.current_location AS location, b.canonical_next_apparatus_id AS destination,
           b.canonical_current_apparatus_id AS current_machine, b.parent_batch_id AS parent,
           b.description AS note, b.payload_json->'waste_split' AS waste_split, b.total_waste AS waste, b.payload_json->>'total_waste_uom' AS unit,
           b.rezka_bosma_waste AS printing, b.rezka_lamination_waste AS laminate, b.rezka_edge_waste AS edge,
           b.lamination_print_leftover_rolls AS printed_left, b.lamination_film_leftover_rolls AS film_left,
           b.return_ink_kg AS ink, b.payload_json->>'rezka_frame_issues' AS issues,
           b.payload_json->>'qolip_code' AS plate, b.payload_json->>'rezka_kadr_count' AS frames
    FROM quantities b JOIN producers p USING(batch_id)
), sessions AS (
    -- The current session owner is descriptive only. Each batch keeps its own producer.
    SELECT s.order_id AS oid,s.session_id AS session,s.canonical_apparatus_id AS machine,
           s.stage_node_id AS node,s.worker_ref AS worker,s.worker_display_name AS person,
           s.worker_role AS role,s.status,s.started_at AS started,s.updated_at AS updated,
           s.payload_json->>'last_action' AS last_action,s.payload_json->>'description' AS note,
           s.payload_json->>'issue_note' AS issue,s.payload_json->'complete_without_output' AS no_output
    FROM mini_order_run_sessions s,report_window w
    WHERE s.started_at < w.hi AND (s.updated_at>=w.lo OR s.status IN ('active','paused','roll_detached','frozen')
          OR EXISTS (SELECT FROM batches b WHERE b.session=s.session_id))
), pallets AS (
    SELECT b.order_id AS oid,p.node,b.canonical_apparatus_id AS machine,p.worker,b.worker_display_name AS producer,
           b.batch_id AS batch,m.movement_id,m.paddon_id,d.code AS pallet,d.location,m.kind,m.at_time,m.person
    FROM pallet_moves m JOIN mini_progress_batches b ON b.batch_id=m.progress_batch_id
    JOIN producers p ON p.batch_id=b.batch_id LEFT JOIN mini_paddons d ON d.id=m.paddon_id
), waste_bins AS (
    SELECT e.order_id AS oid,e.apparatus_id AS machine,s.stage_node_id AS node,e.actor_ref AS worker,
           e.actor_display_name AS person,e.actor_role AS role,e.id,e.origin,e.session_id AS session,
           e.cycle_id,e.created_at AS at_time,e.reported_units::numeric/1000000 AS reported_kg,
           e.accounting_units::numeric/1000000 AS recorded_kg,e.reason,e.waste_kind
    FROM mini_waste_accounting e LEFT JOIN mini_order_run_sessions s USING(session_id), report_window w
    WHERE e.created_at>=w.lo AND e.created_at<w.hi
), scans AS (
    SELECT i.order_id AS oid,i.canonical_apparatus_id AS machine,i.stage_node_id AS node,
           i.worker_ref AS worker,i.worker_display_name AS person,i.claim_id,i.session_id AS session,
           i.batch_id AS batch,i.source_kind,i.source_apparatus,i.qr_payload AS qr,
           to_timestamp(i.linked_at_unix) AS linked,to_timestamp(nullif(i.returned_at_unix,0)) AS returned
    FROM mini_scanned_wip_inputs i,report_window w
    WHERE (to_timestamp(i.linked_at_unix)>=w.lo AND to_timestamp(i.linked_at_unix)<w.hi)
       OR (to_timestamp(i.returned_at_unix)>=w.lo AND to_timestamp(i.returned_at_unix)<w.hi)
), materials AS (
    SELECT r.order_id AS oid, r.canonical_apparatus_id AS machine, r.event_type AS kind, r.occurred_at AS at_time,
           r.item_code AS item,r.item_name AS name,r.barcode,r.warehouse,r.qty_delta AS delta,r.uom AS unit,
           r.event_id,r.actor_display_name AS person,r.actor_role AS role,r.stock_status_before AS previous,
           -- Custody of a material is distinct from production work.
           CASE WHEN r.actor_role IN ('aparatchi','rezka_master','worker') THEN r.actor_ref
                WHEN r.owner_role IN ('aparatchi','rezka_master','worker') THEN r.owner_ref END AS worker,
           CASE WHEN r.actor_role IN ('aparatchi','rezka_master','worker') THEN r.actor_display_name
                ELSE r.owner_display_name END AS producer,
           r.source_type,r.source_id,r.owner_role,
           r.owner_display_name AS owner, r.stock_status_after AS status
    FROM mini_raw_material_events r, report_window w
    WHERE r.occurred_at >= w.lo AND r.occurred_at < w.hi AND nullif(r.order_id,'') IS NOT NULL
), paint AS (
    SELECT p.order_id AS oid,p.canonical_apparatus_id AS machine,p.created_at AS at_time,
           p.id,p.sender_display_name AS person,p.sender_ref AS worker,p.sender_role AS role,p.status,
           p.rasxot_mix_total,p.astatka_mix_total,p.rasxot_alcohol,p.astatka_alcohol,
           p.final_used_alcohol,p.rasxot_pure_paint,p.astatka_pure_paint,p.final_used_paint
    FROM mini_returned_paint_requests p, report_window w WHERE p.created_at>=w.lo AND p.created_at<w.hi
), history AS (
    SELECT b.order_id AS oid,b.canonical_apparatus_id AS machine,p.worker,b.worker_display_name AS producer,
           p.node,l.id::text AS event_id,l.stock_id::text AS stock_id,b.batch_id AS batch,l.accepted_at AS at_time, 'Ombor qabuli' AS kind,l.paddon_code AS pallet,
           l.warehouse,l.item_code AS item,l.qty,l.uom AS unit,l.accepted_by_display_name AS person,
           NULL::text AS old_value,NULL::text AS new_value,NULL::text AS reason
    FROM mini_paddon_receipt_lines l JOIN mini_progress_batches b ON b.batch_id=l.progress_batch_id JOIN producers p ON p.batch_id=b.batch_id, report_window w
    WHERE l.accepted_at>=w.lo AND l.accepted_at<w.hi
    UNION ALL
    SELECT b.order_id,b.canonical_apparatus_id,p.worker,b.worker_display_name,p.node,c.id::text,NULL,b.batch_id,c.created_at,
           'Tuzatish',NULL,NULL,b.label_item_code,NULL,NULL,c.actor_display_name,c.old_values::text,c.new_values::text,c.reason
    FROM mini_progress_batch_corrections c JOIN mini_progress_batches b USING(batch_id) JOIN producers p USING(batch_id),report_window w
    WHERE c.created_at>=w.lo AND c.created_at<w.hi
    UNION ALL
    SELECT e.order_id,NULL,NULL,NULL,NULL,e.event_id::text,NULL,NULL,e.created_at,'Buyurtma holati',NULL,NULL,NULL,NULL,NULL,
           e.actor_display_name,e.from_status,e.to_status,e.reason
    FROM mini_production_order_lifecycle_events e,report_window w WHERE e.created_at>=w.lo AND e.created_at<w.hi
), leftovers AS (
    SELECT order_id AS oid,canonical_apparatus_id AS machine,worker_ref AS worker,worker_display_name AS person,
           report_id,from_at AS started, to_at AS at_time,'Laminatsiya' AS kind,lamination_print_leftover_rolls AS printed_left,
           lamination_film_leftover_rolls AS film_left,total_waste AS waste,NULL::numeric AS printing,
           NULL::numeric AS laminate,NULL::numeric AS edge,description AS note,waste_split
    FROM mini_laminatsiya_astatka_reports, report_window w WHERE to_at>=w.lo AND to_at<w.hi
    UNION ALL
    SELECT order_id,canonical_apparatus_id,worker_ref,worker_display_name,report_id,from_at,to_at,'Rezka',NULL,NULL,total_waste,
           rezka_bosma_waste,rezka_lamination_waste,rezka_edge_waste,description,NULL
    FROM mini_rezka_astatka_reports,report_window w WHERE to_at>=w.lo AND to_at<w.hi
    UNION ALL
    SELECT order_id,apparatus,NULL,NULL,report_id,to_timestamp(from_at_unix),to_timestamp(to_at_unix),'Bosma',NULL,NULL,
           (report_json->>'total_waste')::numeric,NULL,NULL,NULL,report_json->>'description',report_json->'waste_split'
    FROM mini_bosma_astatka_reports,report_window w WHERE to_timestamp(to_at_unix)>=w.lo AND to_timestamp(to_at_unix)<w.hi
), plates AS (
    SELECT b.order_id AS oid, b.canonical_apparatus_id AS machine,p.worker,
           b.worker_display_name AS person,p.node,c.production_completed_at AS at_time,c.cycle_id,b.batch_id AS batch,c.qolip_code_key AS code,c.meter AS meters
    FROM mini_qolip_mileage_contributions c JOIN mini_progress_batches b USING(batch_id) JOIN producers p USING(batch_id),report_window w
    WHERE c.production_completed_at>=w.lo AND c.production_completed_at<w.hi
), included AS (
    SELECT oid FROM batches UNION SELECT oid FROM events UNION SELECT oid FROM materials
    UNION SELECT oid FROM history UNION SELECT oid FROM paint UNION SELECT oid FROM leftovers
    UNION SELECT oid FROM plates UNION SELECT oid FROM sessions UNION SELECT oid FROM pallets
    UNION SELECT oid FROM waste_bins UNION SELECT oid FROM scans
    UNION SELECT id FROM mini_orders,report_window w WHERE created_at>=w.lo AND created_at<w.hi
    UNION SELECT id FROM mini_production_maps,report_window w
        WHERE order_id IS NOT NULL AND created_at<w.hi AND (created_at>=w.lo OR
            (operational_status IN ('not_started','waiting_next_stage','ready','print_preflight','partially_completed')
             AND lifecycle_status NOT IN ('cancelled','closed') AND operational_status_changed_at<w.hi))
), ids AS (
    SELECT oid FROM included WHERE (cardinality($4::text[])=0 OR oid=ANY($4)) AND nullif(oid,'') IS NOT NULL AND oid NOT LIKE 'training-%' AND oid NOT LIKE 'demo-%'
), orders AS (
    SELECT i.oid,coalesce(nullif(o.order_number,''),nullif(m.order_number,''),nullif(o.code,''),nullif(m.code,''),i.oid) AS number,
           coalesce(o.customer_name,m.map_json->>'customer_name') AS customer,
           coalesce(o.product_name,m.title) AS product,coalesce(o.product_code,m.product_code) AS item,
           coalesce(o.kg::text,m.map_json->>'order_kg') AS kg,coalesce(o.width_mm,m.width_mm) AS width,
           coalesce(o.roll_count,m.roll_count) AS rolls,coalesce(o.created_at,m.created_at) AS created,
           coalesce(m.operational_status,o.status) AS status,m.lifecycle_status AS lifecycle,m.map_json AS map,
           m.flow_status,m.stock_status,m.production_completed_at AS completed,m.closed_at,m.completion_outcome,
           coalesce(m.map_json->>'image_id', o.calculation_json->>'image_id') AS image_id,
           coalesce(o.code,m.code) AS code,
           o.calculation_json#>>'{production_options,print_method}' AS method,
           o.calculation_json->>'frame_count' AS frames,o.calculation_json->>'frame_product_size_mm' AS frame_size,
           o.calculation_json->>'waste_percent' AS waste_percent,o.calculation_json->>'edge_allowance_mm' AS allowance,
           coalesce(o.calculation_json->>'print_val_size_mm',m.map_json->>'print_val_size_mm') AS cylinder,
           m.map_json->>'standard_print_side' AS side
    FROM ids i LEFT JOIN mini_orders o ON o.id=i.oid LEFT JOIN mini_production_maps m ON m.id=i.oid
), products AS (
    SELECT p.order_id AS oid,p.item_code AS item,p.product_name AS product,p.material_display AS material,
           p.color,p.layers_json AS layers,p.note
    FROM mini_order_products p JOIN ids i ON p.order_id=i.oid
), states AS (
    SELECT t.oid,t.node,t.machine,t.state,t.at_time FROM transitions t JOIN ids USING(oid) WHERE t.next_at IS NULL
)
-- Filtering returns route and participation keys only, never the roll payloads.
-- JSON text avoids re-encoding each array as jsonb and then back to text.
SELECT (CASE WHEN $5::boolean THEN json_build_object(
    'orders', (SELECT json_agg(json_build_object('oid',oid,'map',map) ORDER BY number,oid) FROM orders),
    'states', (SELECT json_agg(s) FROM states s),
    'batches', (SELECT json_agg(b) FROM (SELECT DISTINCT oid,machine,node,worker FROM batches) b),
    'events', (SELECT json_agg(e) FROM (SELECT DISTINCT oid,machine,node,worker,role FROM events) e),
    'materials', CASE WHEN $6::boolean THEN (SELECT json_agg(a) FROM (
        SELECT oid,machine,node,worker FROM history
        UNION SELECT oid,machine,NULL,worker FROM materials
        UNION SELECT oid,machine,NULL,worker FROM leftovers
        UNION SELECT oid,machine,node,worker FROM plates
        UNION SELECT oid,machine,node,worker FROM pallets
        UNION SELECT oid,machine,node,worker FROM scans
    ) a WHERE nullif(worker,'') IS NOT NULL) END,
    'sessions', CASE WHEN $6::boolean THEN (SELECT json_agg(a) FROM (
        SELECT oid,machine,node,worker,role FROM sessions
        UNION SELECT oid,machine,NULL,worker,role FROM paint
        UNION SELECT oid,machine,node,worker,role FROM waste_bins
    ) a WHERE nullif(worker,'') IS NOT NULL) END
) ELSE json_build_object(
    'generated',transaction_timestamp(), 'version',1,
    'from',$1::text,'until',$2::text,
    'sessions',coalesce((SELECT json_agg(s ORDER BY s.started,s.session) FROM sessions s JOIN ids USING(oid)),'[]'),
    'pallets',coalesce((SELECT json_agg(p ORDER BY p.at_time,p.movement_id) FROM pallets p JOIN ids USING(oid)),'[]'),
    'waste_bins',coalesce((SELECT json_agg(b ORDER BY b.at_time) FROM waste_bins b JOIN ids USING(oid)),'[]'),
    'scans',coalesce((SELECT json_agg(s ORDER BY s.linked) FROM scans s JOIN ids USING(oid)),'[]'),
    'orders',coalesce((SELECT json_agg(o ORDER BY o.number,o.oid) FROM orders o),'[]'),
    'products',coalesce((SELECT json_agg(p ORDER BY p.item) FROM products p),'[]'),
    'states',coalesce((SELECT json_agg(s) FROM states s),'[]'),
    'batches',coalesce((SELECT json_agg(b ORDER BY b.finished,b.batch) FROM batches b),'[]'),
    'events',coalesce((SELECT json_agg(e ORDER BY e.at_time) FROM events e),'[]'),
    'materials',coalesce((SELECT json_agg(m ORDER BY m.at_time) FROM materials m JOIN ids USING(oid)),'[]'),
    'paint',coalesce((SELECT json_agg(p ORDER BY p.at_time) FROM paint p JOIN ids USING(oid)),'[]'),
    'history',coalesce((SELECT json_agg(h ORDER BY h.at_time) FROM history h JOIN ids USING(oid)),'[]'),
    'leftovers',coalesce((SELECT json_agg(l ORDER BY l.at_time) FROM leftovers l JOIN ids USING(oid)),'[]'),
    'plates',coalesce((SELECT json_agg(p) FROM plates p JOIN ids USING(oid)),'[]')
) END)::text
