-- Historical preparation work, independent of production and stock ledgers.
CREATE TABLE mini_preparation_cut_acknowledgements (
    order_id text NOT NULL REFERENCES mini_production_maps(id) ON DELETE CASCADE,
    material_id text NOT NULL,
    specification_key text NOT NULL,
    confirmed_by text NOT NULL,
    confirmed_at timestamptz NOT NULL DEFAULT now(),
    request_id text NOT NULL,
    request_digest text NOT NULL,
    PRIMARY KEY (order_id, material_id, specification_key)
);
CREATE INDEX mini_preparation_cut_ack_request
    ON mini_preparation_cut_acknowledgements (confirmed_by, request_id);
GRANT SELECT, INSERT ON mini_preparation_cut_acknowledgements TO mini_rs_erp;

CREATE FUNCTION mini_notify_preparation_ack() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_notify('mini_inventory_live', 'split');
    RETURN NULL;
END;
$$;
CREATE TRIGGER mini_preparation_cut_ack_changed
    AFTER INSERT OR DELETE ON mini_preparation_cut_acknowledgements
    FOR EACH STATEMENT EXECUTE FUNCTION mini_notify_preparation_ack();
