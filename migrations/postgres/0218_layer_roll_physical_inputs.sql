-- Snapshot the inputs at mount time. Legacy counters have no historical GSM snapshot.
ALTER TABLE public.mini_layer_roll_readings
    ADD COLUMN film_gsm double precision CHECK (film_gsm IS NULL OR
        (barcode IS NOT NULL AND film_gsm > 0 AND film_gsm < 'Infinity'::float8)),
    ADD COLUMN roll_width_mm double precision CHECK (roll_width_mm IS NULL OR
        (barcode IS NOT NULL AND roll_width_mm > 0 AND roll_width_mm < 'Infinity'::float8));
