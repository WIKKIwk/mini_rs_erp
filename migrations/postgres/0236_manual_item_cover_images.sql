CREATE TABLE mini_item_manual_covers (
    item_code text PRIMARY KEY REFERENCES mini_items(code) ON UPDATE CASCADE ON DELETE CASCADE,
    image_id text NOT NULL UNIQUE,
    body bytea NOT NULL CHECK (octet_length(body) > 0),
    updated_by text NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now()
);
