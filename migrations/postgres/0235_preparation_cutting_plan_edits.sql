CREATE TABLE mini_preparation_cutting_plan_edits (
    job_id BIGINT NOT NULL REFERENCES mini_preparation_cutting_jobs(id),
    revision BIGINT NOT NULL CHECK (revision > 0),
    master_ref TEXT NOT NULL,
    request_id TEXT NOT NULL,
    request_json JSONB NOT NULL,
    before_plan JSONB NOT NULL,
    after_plan JSONB NOT NULL,
    edited_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (job_id, revision),
    UNIQUE (job_id, request_id)
);

GRANT SELECT, INSERT ON mini_preparation_cutting_plan_edits TO mini_rs_erp;
