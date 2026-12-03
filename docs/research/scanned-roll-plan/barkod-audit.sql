-- PostgreSQL 18. Tashqi bo‘shliqlar, kolliziyalar va buyurtmadagi biriktirishlar soni.
-- Barcha natijalar jamlangan. So‘rov barkod qiymatlarini chiqarmaydi.
BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;
SET LOCAL statement_timeout = '30s';

WITH groups AS (
    SELECT 'ombor' AS manba, lower(btrim(barcode)) AS kalit, count(*) AS n,
           count(*) FILTER (WHERE barcode <> btrim(barcode)) AS padded
    FROM mini_raw_material_stock GROUP BY lower(btrim(barcode))
    UNION ALL
    SELECT 'biriktirish', lower(btrim(barcode)), count(*),
           count(*) FILTER (WHERE barcode <> btrim(barcode))
    FROM mini_raw_material_assignments GROUP BY lower(btrim(barcode))
)
SELECT labels.manba, coalesce(sum(n), 0) AS jami_qator,
       coalesce(sum(padded), 0) AS chetida_boshliq_bor,
       count(*) FILTER (WHERE n > 1) AS bir_xil_kalit_guruhlari
FROM (VALUES ('ombor'), ('biriktirish')) labels(manba)
LEFT JOIN groups USING (manba)
GROUP BY labels.manba ORDER BY labels.manba;

SELECT count(*) AS biriktirish_bor_buyurtmalar,
       percentile_disc(0.5) WITHIN GROUP (ORDER BY n) AS median_rulon,
       percentile_disc(0.95) WITHIN GROUP (ORDER BY n) AS p95_rulon,
       max(n) AS eng_kop_rulon
FROM (SELECT count(*) AS n FROM mini_raw_material_assignments GROUP BY order_id) orders;

SELECT indexrelid::regclass AS indeks, indisvalid AS yaroqli,
       indisready AS yozuvga_tayyor, pg_get_indexdef(indexrelid) AS tarif
FROM pg_index WHERE indrelid IN ('mini_raw_material_stock'::regclass,
                                  'mini_raw_material_assignments'::regclass)
ORDER BY indrelid, indexrelid;
COMMIT;
