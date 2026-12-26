-- Self-chosen codes must stay out of the recoverable administrator code vault.
ALTER TABLE mini_auth_accounts ADD COLUMN personal_code boolean NOT NULL DEFAULT false;
ALTER TABLE mini_preparation_worker_credentials ADD COLUMN personal_code boolean NOT NULL DEFAULT false;
