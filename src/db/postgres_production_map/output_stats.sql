, buckets AS (
    SELECT (ordinality - 1)::integer AS ordinal,
           value->>'start' AS start, value->>'end' AS "end",
           (value->>'is_partial')::boolean AS is_partial,
           (value->>'start_utc')::timestamptz AS lo,
           (value->>'end_utc')::timestamptz AS hi
    FROM jsonb_array_elements($5::jsonb) WITH ORDINALITY
), aggregated AS (
    SELECT q.canonical_apparatus_id AS apparatus_id, b.ordinal,
           count(*) AS batch_count,
           COALESCE(sum(q.meters), 0) AS meters,
           count(*) FILTER (WHERE q.meters IS NULL) AS meters_missing,
           COALESCE(sum(q.net_kg), 0) AS net_kg,
           count(*) FILTER (WHERE q.net_kg IS NULL) AS kg_missing
    FROM quantities q JOIN buckets b ON q.production_completed_at >= b.lo AND q.production_completed_at < b.hi
    GROUP BY q.canonical_apparatus_id, b.ordinal
), selected AS (
    SELECT value->>'id' AS id, value->>'name' AS name FROM jsonb_array_elements($6::jsonb)
), points AS (
    SELECT s.id, b.*,
           COALESCE(a.batch_count, 0) AS batch_count,
           COALESCE(a.meters, 0) AS meters, COALESCE(a.meters_missing, 0) AS meters_missing,
           COALESCE(a.net_kg, 0) AS net_kg, COALESCE(a.kg_missing, 0) AS kg_missing
    FROM selected s CROSS JOIN buckets b
    LEFT JOIN aggregated a ON a.apparatus_id = s.id AND a.ordinal = b.ordinal
), series AS (
    SELECT s.id,
      jsonb_build_object('apparatus_id', s.id, 'apparatus_name', s.name,
        'totals', jsonb_build_object(
          'batch_count', COALESCE(sum(p.batch_count), 0),
          'meters', jsonb_build_object('value', CASE WHEN COALESCE(sum(p.meters_missing), 0) = 0 THEN COALESCE(sum(p.meters), 0) END,
            'known_value', COALESCE(sum(p.meters), 0), 'missing_count', COALESCE(sum(p.meters_missing), 0)),
          'net_kg', jsonb_build_object('value', CASE WHEN COALESCE(sum(p.kg_missing), 0) = 0 THEN COALESCE(sum(p.net_kg), 0) END,
            'known_value', COALESCE(sum(p.net_kg), 0), 'missing_count', COALESCE(sum(p.kg_missing), 0))),
        'points', COALESCE(jsonb_agg(jsonb_build_object(
          'start', p.start, 'end', p."end", 'is_partial', p.is_partial, 'batch_count', p.batch_count,
          'meters', jsonb_build_object('value', CASE WHEN p.meters_missing = 0 THEN p.meters END,
            'known_value', p.meters, 'missing_count', p.meters_missing),
          'net_kg', jsonb_build_object('value', CASE WHEN p.kg_missing = 0 THEN p.net_kg END,
            'known_value', p.net_kg, 'missing_count', p.kg_missing)) ORDER BY p.ordinal)
          FILTER (WHERE p.ordinal IS NOT NULL), '[]'::jsonb)) AS value
    FROM selected s LEFT JOIN points p ON p.id = s.id GROUP BY s.id, s.name
), coverage AS (
    SELECT count(*) FILTER (WHERE NOT timed) AS unknown_count,
           count(*) FILTER (WHERE timed AND COALESCE(payload_json #>> '{production_timing_source,completion}', '') NOT IN ('', 'output_event')) AS approximate_count
    FROM eligible
)
SELECT ($7::jsonb || jsonb_build_object(
    'coverage', jsonb_build_object('complete', c.unknown_count = 0,
      'approximate_timestamp_count', c.approximate_count,
      'excluded_unknown_timestamp_count', c.unknown_count,
      'warnings', '[]'::jsonb
        || CASE WHEN c.approximate_count > 0 THEN jsonb_build_array(jsonb_build_object(
             'code', 'approximate_production_timestamps', 'count', c.approximate_count)) ELSE '[]'::jsonb END
        || CASE WHEN c.unknown_count > 0 THEN jsonb_build_array(jsonb_build_object(
             'code', 'excluded_unknown_production_timestamps', 'count', c.unknown_count)) ELSE '[]'::jsonb END),
    'series', COALESCE((SELECT jsonb_agg(value ORDER BY id) FROM series), '[]'::jsonb)))::text
FROM coverage c
