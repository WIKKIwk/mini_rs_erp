ALTER TABLE mini_preparation_cutting_jobs
    ADD COLUMN roll_detached boolean NOT NULL DEFAULT false,
    ADD COLUMN control_state text NOT NULL DEFAULT 'active'
        CHECK (control_state IN ('active', 'freeze_requested', 'frozen',
                                 'early_close_requested', 'early_closed', 'cancelled')),
    ADD COLUMN control_note text NOT NULL DEFAULT '';

UPDATE mini_preparation_cutting_jobs j
SET roll_detached = COALESCE((
    SELECT e.action = 'pause' AND e.command->>'action' = 'detach_roll'
    FROM mini_preparation_cutting_events e
    WHERE e.job_id = j.id AND e.action IN ('start', 'pause', 'resume')
    ORDER BY e.revision DESC LIMIT 1
), false)
WHERE j.status = 'paused';

DROP INDEX mini_preparation_cutting_active;
CREATE UNIQUE INDEX mini_preparation_cutting_active
    ON mini_preparation_cutting_jobs (team_id)
    WHERE status = 'in_progress' OR (status = 'paused' AND NOT roll_detached);

ALTER TABLE mini_preparation_cutting_events ALTER COLUMN worker_id DROP NOT NULL;
ALTER TABLE mini_preparation_cutting_events DROP CONSTRAINT mini_preparation_cutting_events_action_check;
ALTER TABLE mini_preparation_cutting_events ADD CONSTRAINT mini_preparation_cutting_events_action_check
    CHECK ((action = 'master_control' AND worker_id IS NULL AND command ? 'master_ref')
        OR (action IN ('start', 'pause', 'resume', 'remainder', 'complete') AND worker_id IS NOT NULL));

CREATE FUNCTION mini_notify_preparation_cutting() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_notify('mini_preparation_cutting_live', NEW.team_id::text);
    RETURN NULL;
END
$$;
CREATE TRIGGER mini_preparation_cutting_changed
    AFTER INSERT OR UPDATE ON mini_preparation_cutting_jobs
    FOR EACH ROW EXECUTE FUNCTION mini_notify_preparation_cutting();
