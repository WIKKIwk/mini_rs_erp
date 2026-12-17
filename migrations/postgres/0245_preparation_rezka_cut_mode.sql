-- Existing starts retain their original automatic cut until the next cycle.
ALTER TABLE mini_preparation_split_starts
    ADD COLUMN cut_mode text CHECK (cut_mode IN ('halves','direct','small'));
