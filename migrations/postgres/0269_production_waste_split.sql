-- Older measurements cannot be attributed to either material.
ALTER TABLE mini_laminatsiya_astatka_reports
    ALTER COLUMN total_waste DROP NOT NULL,
    ADD COLUMN waste_split jsonb,
    ADD CONSTRAINT lamination_waste_measurements CHECK (
        (total_waste IS NOT NULL AND waste_split IS NULL) OR
        (total_waste IS NULL AND waste_split IS NOT NULL
         AND waste_split ?& ARRAY['clean_kg','film_kg']
         AND jsonb_typeof(waste_split->'clean_kg') = 'number'
         AND jsonb_typeof(waste_split->'film_kg') = 'number'
         AND (waste_split->>'clean_kg')::numeric >= 0
         AND (waste_split->>'film_kg')::numeric >= 0)
    );

ALTER TABLE mini_waste_bin_entries
    ADD COLUMN waste_kind text CHECK (waste_kind IN ('clean', 'film'));
