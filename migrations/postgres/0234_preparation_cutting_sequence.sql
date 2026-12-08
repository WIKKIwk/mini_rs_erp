ALTER TABLE mini_preparation_cutting_jobs
    ADD COLUMN queue_position BIGINT CHECK (queue_position > 0);

CREATE INDEX mini_preparation_cutting_team_completed
    ON mini_preparation_cutting_jobs (team_id, completed_at DESC, id DESC)
    WHERE status = 'completed';
