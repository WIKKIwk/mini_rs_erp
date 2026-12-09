CREATE TABLE mini_order_document_numbers (
    order_id text PRIMARY KEY REFERENCES mini_production_maps(id) ON DELETE CASCADE,
    number text NOT NULL CHECK (char_length(number) BETWEEN 1 AND 120),
    revision bigint NOT NULL DEFAULT 1 CHECK (revision > 0),
    updated_by_role text NOT NULL,
    updated_by_ref text NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now()
);
