ALTER TABLE mini_workers ADD COLUMN preparation_only BOOLEAN NOT NULL DEFAULT false;

CREATE TABLE mini_preparation_teams (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    master_ref TEXT UNIQUE REFERENCES mini_system_users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE mini_preparation_team_memberships (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    team_id BIGINT NOT NULL REFERENCES mini_preparation_teams(id),
    worker_id TEXT NOT NULL REFERENCES mini_workers(id),
    level TEXT NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_by TEXT NOT NULL,
    ended_at TIMESTAMPTZ,
    ended_by TEXT,
    CHECK (ended_at IS NULL OR ended_at >= started_at)
);

CREATE UNIQUE INDEX mini_preparation_current_worker_team
    ON mini_preparation_team_memberships (worker_id) WHERE ended_at IS NULL;
CREATE INDEX mini_preparation_current_team_members
    ON mini_preparation_team_memberships (team_id) WHERE ended_at IS NULL;

INSERT INTO mini_preparation_teams (master_ref)
SELECT DISTINCT preparation_owner_ref FROM mini_workers WHERE preparation_owner_ref IS NOT NULL;

UPDATE mini_workers SET preparation_only = true WHERE preparation_owner_ref IS NOT NULL;

INSERT INTO mini_preparation_team_memberships
    (team_id, worker_id, level, started_at, started_by, ended_at, ended_by)
SELECT t.id, w.id, w.level, w.created_at, w.preparation_owner_ref,
       CASE WHEN NOT w.active THEN GREATEST(w.created_at, COALESCE(w.deactivated_at, now())) END,
       CASE WHEN NOT w.active THEN w.preparation_owner_ref END
FROM mini_workers w
JOIN mini_preparation_teams t ON t.master_ref = w.preparation_owner_ref;

ALTER TABLE mini_workers DROP COLUMN preparation_owner_ref;

GRANT SELECT, INSERT, UPDATE ON mini_preparation_teams, mini_preparation_team_memberships TO mini_rs_erp;
GRANT USAGE ON SEQUENCE mini_preparation_teams_id_seq, mini_preparation_team_memberships_id_seq TO mini_rs_erp;
