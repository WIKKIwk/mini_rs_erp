-- One Google identity per ERP profile. Each additional role requires its own
-- authenticated link. Never infer ownership from the email address or phone.
CREATE TABLE mini_google_account_links (
    profile_role text NOT NULL,
    principal_ref text NOT NULL CHECK (principal_ref <> ''),
    phone text NOT NULL,
    credential_version bytea NOT NULL CHECK (octet_length(credential_version) = 32),
    google_subject text NOT NULL CHECK (google_subject <> ''),
    email text NOT NULL,
    revision text NOT NULL,
    PRIMARY KEY (profile_role, principal_ref)
);
CREATE INDEX mini_google_account_links_subject ON mini_google_account_links (google_subject);
GRANT SELECT, INSERT, UPDATE, DELETE ON mini_google_account_links TO mini_rs_erp;
