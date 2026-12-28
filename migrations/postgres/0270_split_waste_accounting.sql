-- Keep the request identity when a corrected measurement becomes zero.
ALTER TABLE mini_waste_bin_entries
    DROP CONSTRAINT mini_waste_bin_entries_reported_units_check,
    ADD CONSTRAINT mini_waste_bin_entries_reported_units_check CHECK (
        reported_units > 0 OR (reported_units = 0 AND origin = 'production' AND waste_kind IS NOT NULL)
    );
GRANT UPDATE (reported_units, reconcile_manual) ON mini_waste_bin_entries TO mini_rs_erp;
GRANT DELETE ON mini_waste_bin_manual_coverage TO mini_rs_erp;

-- Physical weighing uses units. Worker reports attribute covered deposits to
-- their measured materials and show only the remaining unclassified balance.
CREATE VIEW mini_waste_accounting AS
SELECT e.*,
    CASE WHEN e.waste_kind IS NOT NULL THEN e.reported_units
         WHEN e.origin = 'manual' THEN e.units - COALESCE((
             SELECT sum(c.units)::bigint FROM mini_waste_bin_manual_coverage c
             JOIN mini_waste_bin_entries r ON r.id = c.report_id
             WHERE c.manual_entry_id = e.id AND r.waste_kind IS NOT NULL
         ), 0)
         ELSE e.units END AS accounting_units
FROM mini_waste_bin_entries e;
ALTER VIEW mini_waste_accounting OWNER TO mini_rs_erp_owner;
GRANT SELECT ON mini_waste_accounting TO mini_rs_erp;
