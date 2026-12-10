ALTER TABLE mini_preparation_team_memberships
    ADD COLUMN apparatus TEXT CHECK (apparatus IN ('preparation', 'large', 'small'));

UPDATE mini_preparation_team_memberships m
SET apparatus = 'preparation'
FROM mini_workers w
WHERE m.worker_id = w.id AND m.ended_at IS NULL AND w.preparation_only;
