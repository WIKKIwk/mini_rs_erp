-- All values and totals share this one snapshot/pipeline. batch_id is the
-- primary key; no session/event/paddon join can multiply physical outputs.
WITH eligible AS MATERIALIZED (
    SELECT b.*,
           (production_completed_at IS NOT NULL AND isfinite(production_completed_at)
            AND production_completed_at > to_timestamp(0)
            AND COALESCE(payload_json #>> '{production_timing_source,completion}', '') <> 'unknown') AS timed
    FROM mini_progress_batches b
    WHERE canonical_apparatus_id = ANY($4::text[])
      AND COALESCE(payload_json->>'origin', '') <> 'layer_remainder'
      AND wip_status <> 'peremotka'
      AND order_id NOT LIKE 'training-%' AND order_id NOT LIKE 'demo-%'
      AND ((action = 'pause' AND status IN ('paused', 'resumed'))
        OR (action = 'detach_roll' AND status IN ('roll_detached', 'resumed'))
        OR (action IN ('roll_complete', 'complete') AND status = 'completed'))
      AND ((production_completed_at >= $1::text::timestamptz
            AND production_completed_at < $2::text::timestamptz
            AND production_completed_at < $3::text::timestamptz)
        OR production_completed_at IS NULL OR NOT isfinite(production_completed_at)
        OR production_completed_at <= to_timestamp(0)
        OR payload_json #>> '{production_timing_source,completion}' = 'unknown')
), correction_values AS (
    SELECT c.batch_id, c.new_revision, c.id,
      CASE WHEN jsonb_typeof(old_values->'finished_goods_kg') = 'number'
           THEN round((old_values->>'finished_goods_kg')::numeric, 6) END AS old_kg,
      CASE WHEN jsonb_typeof(new_values->'finished_goods_kg') = 'number'
           THEN round((new_values->>'finished_goods_kg')::numeric, 6) END AS new_kg
    FROM mini_progress_batch_corrections c JOIN eligible b USING (batch_id)
    WHERE b.timed AND c.new_revision > 0 AND c.new_revision <= b.revision
), kg_changes AS (
    -- Same kg-only audit rule as paddon/weights.rs: a later description, meter
    -- or tare correction must not replace independently measured gross.
    SELECT DISTINCT ON (batch_id) batch_id,
           CASE WHEN new_kg >= 0 AND new_kg < 1000000000000 THEN new_kg END AS gross
    FROM correction_values
    WHERE (CASE WHEN old_kg >= 0 AND old_kg < 1000000000000 THEN old_kg END)
      IS DISTINCT FROM (CASE WHEN new_kg >= 0 AND new_kg < 1000000000000 THEN new_kg END)
    ORDER BY batch_id, new_revision DESC, id DESC
), raw_quantities AS (
    SELECT b.*,
      CASE WHEN finished_goods_meter IS NOT NULL THEN finished_goods_meter
           WHEN lower(btrim(uom)) IN ('m', 'meter', 'metr') THEN produced_qty END AS raw_meters,
      CASE WHEN c.batch_id IS NOT NULL THEN c.gross
           WHEN b.payload_json->'gross_qty' IS NOT NULL AND b.payload_json->'gross_qty' <> 'null'::jsonb
             THEN CASE WHEN jsonb_typeof(b.payload_json->'gross_qty') = 'number'
                       THEN round((b.payload_json->>'gross_qty')::numeric, 6) END
           ELSE finished_goods_kg END AS gross
    FROM eligible b LEFT JOIN kg_changes c USING (batch_id)
    WHERE b.timed
), quantities AS (
    SELECT *,
      CASE WHEN raw_meters >= 0 AND raw_meters < 1000000000000
           THEN raw_meters END AS meters,
      -- Gross zero is an unknown measurement in the existing ERP contract.
      -- A *net* zero (gross == explicitly known tare) is a real known zero.
      CASE WHEN gross > 0 AND gross < 1000000000000
             THEN CASE WHEN payload_json->'include_bobina_in_net' = 'true'::jsonb
                       THEN gross
                       WHEN bobina_kg >= 0 AND bobina_kg <= gross
                       THEN gross - bobina_kg END
           END AS net_kg
    FROM raw_quantities
)
