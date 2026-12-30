-- Add the UUID default only after existing rows have been marked by NULL.
-- Their printed numeric QR codes must remain valid. New inserts cannot
-- override the token through the runtime role.
ALTER TABLE mini_otk_samples ADD COLUMN label_uuid uuid;
ALTER TABLE mini_otk_samples
    ALTER COLUMN label_uuid SET DEFAULT gen_random_uuid(),
    ADD COLUMN qr_code text GENERATED ALWAYS AS
        ('OTK-' || id::text || coalesce('-' || upper(replace(label_uuid::text, '-', '')), '')) STORED;
ALTER TABLE mini_otk_samples ADD UNIQUE (qr_code);
REVOKE INSERT ON mini_otk_samples FROM mini_rs_erp;
GRANT INSERT (order_id, actor_ref, request_id, snapshot) ON mini_otk_samples TO mini_rs_erp;

ALTER TABLE mini_qolip_samples ADD COLUMN label_uuid uuid;
ALTER TABLE mini_qolip_samples
    ALTER COLUMN label_uuid SET DEFAULT gen_random_uuid(),
    ADD COLUMN qr_code text GENERATED ALWAYS AS
        ('QA-' || id::text || coalesce('-' || upper(replace(label_uuid::text, '-', '')), '')) STORED;
ALTER TABLE mini_qolip_samples ADD UNIQUE (qr_code);
REVOKE INSERT ON mini_qolip_samples FROM mini_rs_erp;
GRANT INSERT (item_code, warehouse, actor_ref, request_id, snapshot) ON mini_qolip_samples TO mini_rs_erp;
