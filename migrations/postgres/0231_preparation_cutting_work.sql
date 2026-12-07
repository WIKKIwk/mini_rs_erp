CREATE TABLE mini_preparation_cutting_jobs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    team_id BIGINT NOT NULL REFERENCES mini_preparation_teams(id),
    submitted_by TEXT NOT NULL,
    request_id TEXT NOT NULL,
    request_json JSONB NOT NULL,
    plan JSONB NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'in_progress', 'paused', 'completed')),
    worker_id TEXT REFERENCES mini_workers(id),
    revision BIGINT NOT NULL DEFAULT 0,
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    UNIQUE (team_id, submitted_by, request_id),
    CHECK ((status = 'pending') = (worker_id IS NULL AND started_at IS NULL)),
    CHECK ((status = 'completed') = (completed_at IS NOT NULL))
);

CREATE INDEX mini_preparation_cutting_queue
    ON mini_preparation_cutting_jobs (team_id, id) WHERE status <> 'completed';
CREATE UNIQUE INDEX mini_preparation_cutting_active
    ON mini_preparation_cutting_jobs (team_id) WHERE status IN ('in_progress', 'paused');
CREATE INDEX mini_preparation_cutting_daily
    ON mini_preparation_cutting_jobs (worker_id, completed_at DESC) WHERE status = 'completed';

CREATE TABLE mini_preparation_cutting_events (
    job_id BIGINT NOT NULL REFERENCES mini_preparation_cutting_jobs(id),
    revision BIGINT NOT NULL,
    request_id TEXT NOT NULL,
    worker_id TEXT NOT NULL REFERENCES mini_workers(id),
    action TEXT NOT NULL CHECK (action IN ('start', 'pause', 'resume', 'remainder', 'complete')),
    command JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (job_id, revision),
    UNIQUE (job_id, request_id)
);

GRANT SELECT, INSERT, UPDATE ON mini_preparation_cutting_jobs TO mini_rs_erp;
GRANT SELECT, INSERT ON mini_preparation_cutting_events TO mini_rs_erp;
GRANT USAGE ON SEQUENCE mini_preparation_cutting_jobs_id_seq TO mini_rs_erp;
