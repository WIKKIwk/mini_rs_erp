-- Retain every confirmation, including existing rollout records. Only one
-- active confirmation may hide a given order/material specification.
ALTER TABLE mini_preparation_cut_acknowledgements
    DROP CONSTRAINT mini_preparation_cut_acknowledgements_pkey,
    ADD COLUMN acknowledgement_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    ADD COLUMN reversed_by text,
    ADD COLUMN reversed_at timestamptz,
    ADD COLUMN reversal_request_id text,
    ADD COLUMN reversal_digest text,
    ADD CONSTRAINT mini_preparation_reversal_complete CHECK (
        num_nonnulls(reversed_by,reversed_at,reversal_request_id,reversal_digest) IN (0,4)
        AND (reversed_by IS NULL OR reversed_by=confirmed_by)
    );

CREATE UNIQUE INDEX mini_preparation_active_cut ON mini_preparation_cut_acknowledgements
    (order_id,material_id,specification_key) WHERE reversed_at IS NULL;
CREATE INDEX mini_preparation_cut_history ON mini_preparation_cut_acknowledgements
    (order_id,material_id,specification_key,acknowledgement_id DESC);
CREATE INDEX mini_preparation_cut_replay ON mini_preparation_cut_acknowledgements
    (reversed_by,reversal_request_id) WHERE reversed_at IS NOT NULL;
GRANT UPDATE (reversed_by,reversed_at,reversal_request_id,reversal_digest)
    ON mini_preparation_cut_acknowledgements TO mini_rs_erp;

-- Migration 0259 already tracks updates for incremental preparation lists.
-- Preserve the older split notification for the legacy picker as well.
DROP TRIGGER mini_preparation_cut_ack_changed ON mini_preparation_cut_acknowledgements;
CREATE TRIGGER mini_preparation_cut_ack_changed
    AFTER INSERT OR DELETE OR UPDATE ON mini_preparation_cut_acknowledgements
    FOR EACH STATEMENT EXECUTE FUNCTION mini_notify_preparation_ack();
