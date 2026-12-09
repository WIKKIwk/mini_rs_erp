ALTER TABLE mini_preparation_worker_credentials
    ADD COLUMN encrypted_code TEXT CHECK (
        encrypted_code IS NULL OR (credential_hash IS NOT NULL AND encrypted_code LIKE 'v1:%')
    );
