-- Active work only. Completion moves the timestamps into the immutable split result.
CREATE TABLE mini_preparation_split_starts (
    stock_id TEXT PRIMARY KEY REFERENCES mini_raw_material_stock(id) ON DELETE CASCADE,
    revision TEXT NOT NULL,
    worker_id TEXT NOT NULL REFERENCES mini_workers(id) ON DELETE RESTRICT,
    apparatus_id TEXT NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX mini_preparation_split_starts_worker ON mini_preparation_split_starts(worker_id);
