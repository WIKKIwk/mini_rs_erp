-- Compare the maintained population with all stored keys at one MVCC snapshot.
BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;
WITH scanned AS (
    SELECT mini_audit_qr_key(qr_payload) AS key, count(*) AS members
    FROM mini_progress_batches WHERE mini_audit_qr_key(qr_payload) IS NOT NULL GROUP BY 1
), differences AS (
    (SELECT * FROM scanned EXCEPT ALL SELECT * FROM mini_audit_qr_groups)
    UNION ALL
    (SELECT * FROM mini_audit_qr_groups EXCEPT ALL SELECT * FROM scanned)
)
SELECT count(*) AS mismatched_groups FROM differences;
EXPLAIN (ANALYZE, BUFFERS) SELECT mini_audit_qr_key(qr_payload)
FROM mini_progress_batches WHERE mini_audit_qr_key(qr_payload) IS NOT NULL
GROUP BY 1 HAVING count(*)>1;
EXPLAIN (ANALYZE, BUFFERS) SELECT key FROM mini_audit_qr_groups WHERE members>1;
COMMIT;
