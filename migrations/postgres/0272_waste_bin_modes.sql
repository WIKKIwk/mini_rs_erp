-- NULL keeps existing single-bin assignments, including non-split machines.
ALTER TABLE mini_waste_bins ADD COLUMN waste_mode text
    CHECK (waste_mode IN ('mixed', 'clean', 'film'));
GRANT UPDATE (waste_mode) ON mini_waste_bins TO mini_rs_erp;
ALTER TABLE mini_waste_bin_cycles ADD COLUMN waste_mode text
    CHECK (waste_mode IN ('mixed', 'clean', 'film'));

-- A mixed bin occupies both slots. Each dedicated bin occupies only its own.
DROP INDEX mini_waste_bins_open_apparatus;
CREATE UNIQUE INDEX mini_waste_bin_clean_slot ON mini_waste_bin_cycles (apparatus_id)
    WHERE sealed_at IS NULL AND waste_mode IS DISTINCT FROM 'film';
CREATE UNIQUE INDEX mini_waste_bin_film_slot ON mini_waste_bin_cycles (apparatus_id)
    WHERE sealed_at IS NULL AND waste_mode IS DISTINCT FROM 'clean';

ALTER TABLE mini_waste_bin_receipts
    ADD COLUMN clean_units bigint,
    ADD COLUMN film_units bigint,
    ADD CONSTRAINT waste_receipt_mass CHECK (
        (clean_units IS NULL AND film_units IS NULL) OR
        (clean_units IS NOT NULL AND film_units IS NOT NULL
         AND clean_units >= 0 AND film_units >= 0
         AND clean_units + film_units = gross_units - tare_units)
    );

-- Attribute covered manual deposits to their physical bin, even when the report
-- was entered after the operator changed bins. Never count the coverage twice.
CREATE VIEW mini_waste_cycle_materials WITH (security_invoker = true) AS
    SELECT cycle_id, sum(units) FILTER (WHERE kind='clean')::bigint AS clean_units,
           sum(units) FILTER (WHERE kind='film')::bigint AS film_units
    FROM (
        SELECT cycle_id, waste_kind AS kind, units FROM mini_waste_bin_entries
        WHERE cycle_id IS NOT NULL AND waste_kind IS NOT NULL
        UNION ALL
        SELECT m.cycle_id, r.waste_kind, c.units FROM mini_waste_bin_manual_coverage c
        JOIN mini_waste_bin_entries m ON m.id = c.manual_entry_id
        JOIN mini_waste_bin_entries r ON r.id = c.report_id
        WHERE m.cycle_id IS NOT NULL AND r.waste_kind IS NOT NULL
    ) parts GROUP BY cycle_id;
ALTER VIEW mini_waste_cycle_materials OWNER TO mini_rs_erp_owner;
GRANT SELECT ON mini_waste_cycle_materials TO mini_rs_erp;

CREATE OR REPLACE VIEW mini_waste_warehouse_balances WITH (security_invoker = true) AS
    SELECT w.warehouse_id, sum(r.gross_units - r.tare_units) / 1000000 AS on_hand_kg,
           count(*) AS receipt_count,
           sum(r.clean_units) / 1000000 AS clean_kg,
           sum(r.film_units) / 1000000 AS film_kg,
           sum(r.gross_units - r.tare_units) FILTER (WHERE r.clean_units IS NULL) / 1000000 AS other_kg
    FROM mini_waste_warehouse_receipts w
    JOIN mini_waste_bin_receipts r ON r.cycle_id = w.cycle_id
    GROUP BY w.warehouse_id;
