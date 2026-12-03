-- pgbench script for the isolated before/after databases described in results.md.
BEGIN;
SELECT set_config('accord_bench.batch',batch_id,true), set_config('accord_bench.original',qr_payload,true)
FROM mini_progress_batches WHERE payload_json->>'origin' IS DISTINCT FROM 'layer_remainder'
AND current_database() IN ('erp_opt_clone','erp_opt_clone_qr_ref') ORDER BY batch_id LIMIT 1;
UPDATE mini_progress_batches SET qr_payload='accord-benchmark-' || batch_id
WHERE batch_id=current_setting('accord_bench.batch');
UPDATE mini_progress_batches SET qr_payload=current_setting('accord_bench.original')
WHERE batch_id=current_setting('accord_bench.batch');
COMMIT;
