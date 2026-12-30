-- Samples survive catalog edits, mold transfers and removal of the original item.
CREATE TABLE mini_qolip_samples (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    item_code text NOT NULL CHECK (btrim(item_code) <> ''),
    warehouse text NOT NULL CHECK (btrim(warehouse) <> ''),
    actor_ref text NOT NULL CHECK (btrim(actor_ref) <> ''),
    request_id text NOT NULL CHECK (btrim(request_id) <> ''),
    snapshot jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    UNIQUE (actor_ref, request_id)
);
CREATE INDEX mini_qolip_samples_history ON mini_qolip_samples(warehouse, item_code, id DESC);
GRANT SELECT, INSERT ON mini_qolip_samples TO mini_rs_erp;
GRANT USAGE ON SEQUENCE mini_qolip_samples_id_seq TO mini_rs_erp;

-- Match the finished-product tree used by the mold catalog, including items
-- that have arrived before their first mold is registered.
CREATE VIEW mini_qolip_sample_products AS
WITH RECURSIVE finished(group_name) AS (
    SELECT lower(name) FROM mini_item_groups
    WHERE lower(name) LIKE '%tayyor%' AND lower(name) LIKE '%mahsulot%'
    UNION
    SELECT lower(child.name) FROM mini_item_groups child
    JOIN finished parent ON lower(child.parent_item_group) = parent.group_name
)
SELECT i.code AS item_code, i.name, COALESCE((
    SELECT string_agg(COALESCE(NULLIF(btrim(c.name), ''), c.ref), ', ' ORDER BY c.name, c.ref)
    FROM mini_customer_items ci JOIN mini_customers c ON c.ref = ci.customer_ref
    WHERE ci.item_code = i.code
), '') AS customer
FROM mini_items i JOIN finished f ON lower(i.item_group) = f.group_name;
GRANT SELECT ON mini_qolip_sample_products TO mini_rs_erp;
