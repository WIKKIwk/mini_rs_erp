# Full backend recovery

The scheduled/manual backup and `make db-backup` now produce one
`*.accord-backup.tar.gz` recovery archive. Download this archive from the server
monitor. A `.dump` alone cannot reconstruct the backend.

## Coverage

The archive contains:

- A full PostgreSQL custom dump: tables, rows, sequences, constraints, triggers,
  functions, owners, grants, and migration history. The accompanying SQL export
  comes from that same dump, not a second database snapshot.
- Runtime `data/`, including access-code/Telegram keys, roles, Telegram
  configuration/drafts, FCM configuration, sessions, preferences, local media,
  and published Android releases.
- Configured state/credential paths outside `data/`, with relocation bindings.
- Iroh endpoint identity and configured gateway TLS files, so their keys are
  retained when separately restarting the transport/gateway services.
- Transactional LMDB copies and SQLite online backups, including committed WAL
  data. Live LMDB locks and SQLite sidecars are not treated as backups.
- Effective configuration and the original dotenv file. On the configured Mac,
  the application's database password and access-code/FCM key are recovered
  from its Keychain entries. Recovery does not require the old Keychain or
  generate replacement encryption keys.
- Backend source and Cargo.lock, plus the running executable when invoked by
  BackupDoctor. Available migration, LMDB and media helper executables are included.
- Configured R2 `chat_media/` and `profile_avatars/` objects, not just URLs.
  R2 credentials need list/read permissions. An unavailable configured object
  store fails the backup instead of silently omitting files.

Media references from the actual PostgreSQL snapshot are checked against the
copied local files/R2 inventory. If concurrent cleanup removed a required file,
the backup fails and must be retried instead of publishing incomplete media.

R2 backups always list the live bucket. Downloads start with up to eight
requests, grow to sixteen after successful batches and back off on throttling
or transient failures. A changed object that fails its If-Match check aborts
the backup.

After verification, the backup script can retain one local copy of the
current media in the private sibling directory `.<backup-directory-name>-r2-cache`.
Treat it as sensitive data. Reuse requires matching endpoint, bucket, access
key ID, category, object key, ETag, size and LastModified, plus a local SHA-256
check. Missing metadata, unreadable files or corruption cause a fresh download.
The cache is disposable and may be removed between runs. If disk space is low,
the refresh drops cached copies. Every archive contains the complete media
payload and can be restored without any earlier snapshot or cache.

Compression produces a single standard gzip stream at level 3. With at least
four available CPUs and one-minute load below 50% of that count, up to four
workers compress 256 KiB blocks. Otherwise up to two workers run. With one CPU,
unknown load or load at 85% or higher, compression runs serially. The writer
rechecks the budget every two seconds and emits blocks in tar order. If worker
startup or parallel compression runs out of resources, it discards the partial
stream and uses standard gzip on the same staged snapshot. No external gzip tool
or mobile format change is required.

The versioned manifest includes SHA-256 and size for every file. Before marking
a new full backup ready, BackupDoctor matches the archive bytes against both
the verified JSON summary and `SHA256SUMS`. Downloads recheck the outer checksum.
Only a verified full backup satisfies the daily schedule. Retention skips
unfinished jobs and keeps the most recent intact full copy even after failures
or database-only imports.

## Build and back up

Build the helper with the backend:

```sh
cargo build --release --locked \
  --bin mini_rs_erp --bin mini_rs_migrate --bin mini_rs_backup_state
```

The runtime launcher also builds the helper when building a release. Deploy
the updated backend and tools to activate the new scheduled/manual format.
Direct execution needs the backend's effective environment and working directory:

```sh
make db-backup
# Configured Mac, including optional cluster role definitions:
python3 tools/db/macos_keychain.py --admin db -- bash tools/db/backup_postgres.sh
```

Directories/files are private (0700/0600). Archives contain credentials and
decrypted runtime secrets; protect them as confidential recovery material.
Copy completed archives and checksums to independently protected storage.
The default local backup directory does not protect against loss of that disk.

## Verify and recover

Use PostgreSQL tools compatible with the source server version, Python 3.9+,
and the runtime dependencies for the backup's OS/architecture. Different
platforms require rebuilding the included source with its Cargo.lock; native
executables and dynamically linked media tools are platform specific.

```sh
python3 tools/db/recovery_bundle.py verify /private/backup.accord-backup.tar.gz
```

Provision a **new, empty PostgreSQL database** with encoding/collation matching
`database/database-info.json` in the archive. Set `MINI_ERP_RESTORE_DATABASE_URL`
to it using an operator credential with permission to create missing application
roles and restore ownership. Supply passwords privately through libpq/your
secret manager. The tool does not replay `globals.sql`, elevate recreated
source roles, or reset existing cluster login passwords.

```sh
python3 tools/db/recovery_bundle.py restore \
  /private/backup.accord-backup.tar.gz \
  --target /srv/accord-recovered
```

The directory must not already exist. Every archive member is verified before
extraction or database mutation. Recovery prepares source/state, relocates
configured paths, restores PostgreSQL in one transaction, and installs the
prepared directory. Missing roles have no administrative privileges; only the
application login receives its recovered password.

The runtime connection retains the original application user/password and uses
the target database's host, port and name. Set
`MINI_ERP_RECOVERY_RUNTIME_DATABASE_URL` to use a separately provisioned login.
The generated `recovery-environment.json` supplies configuration without the
old dotenv/Keychain. The original admin database URL is removed so future
backups cannot accidentally contact the old database.

Stop the original service before starting the recovered one:

```sh
cd /srv/accord-recovered
./run-restored.sh
```

If the executable was unavailable or belongs to another platform:

```sh
cargo build --release --locked --bin mini_rs_erp --bin mini_rs_backup_state
./run-restored.sh
```

The manual recovery command above runs offline because the ERP owns LMDB handles,
cached configuration and network sessions. In-app `.dump` import remains database-only. Replacing a nonempty database with the recovery tool requires
explicit `--replace-database --service-stopped` and an independent pre-restore
backup. Prefer a new database and switch services after checking it.

R2 recovery checks all destination keys for conflicting content before
uploading any missing objects. Each write is conditional and read back for
verification. A network failure can leave some previously missing objects
restored. A retry reuses identical objects. Keep the intended bucket settings
and grant upload permission when objects need recovery.

## Full restore from the mobile admin screen

On a single ERP node, use **Server Monitor → Import backup** and select the
downloaded `.accord-backup.tar.gz` directly. Confirm the full restore only if
you intend to return the data, keys, files and ERP executable to that version.
On mobile, repeated downloads with the same filename get a numeric prefix
so each saved archive remains available. The app uploads up to 8 GiB in
ordered parts of at most 8 MiB. An interrupted chunked upload expires after
three idle minutes. Wait for a verified result after the upload is queued.
Saved sessions also return to the backup date, so sign in again if necessary.
A `.dump` continues to use the separate PostgreSQL-only confirmation and
import path.

### One-time deployment

Use the single-node launcher with an absolute `MINI_ERP_BACKUP_DIR` and
`ACCORD_RECOVERY_ADMIN_FILE` in its service environment. The latter points
to a private file (0600, outside the application, backup and data directories)
containing a PostgreSQL maintenance URL for the same cluster. It must be able
to create a database, restore the original ownership and grants, and create
missing application roles. Keep this URL out of the mobile API, repository,
dotenv and command line. The ordinary backup connection must still be able to
read the entire database and the configured media stores.

`tools/runtime/up_domain.sh` selects the supervisor when the file setting is
present. Other service managers can use this foreground command from the ERP
root in place of directly launching the binary. Preserve the launcher and its
settings on every subsequent boot.

```sh
python3 tools/db/mobile_recovery.py target/release/mini_rs_erp
```

Only archives with a matching server-side SHA-256 origin receipt or an existing
verified original in this server's catalog can be activated. Keep the private
`.full-recovery-trust` directory with the backup catalog. A renamed archive
still works. If this host has lost its trust records or an archive is from a
different architecture, use the offline recovery procedure above after verifying
its provenance. Without the supervisor an archive import fails closed.

The server first takes a full safety backup. The supervisor checks the archive,
stages the application, local stores and keys, and restores a fresh database
named `accord_import_…`. It verifies the recovered application's database
login before writing missing R2 objects. The previous ERP keeps running
during staging. Avoid writes during the operation as later changes stay
with the old database. The launcher
then stops its own child, launches the restored executable on the same address
and waits for `/readyz`. A failed launch returns to the previous installation.
The sibling directory `.<backup-directory-name>-installations` contains
the recovered runtimes and the persistent `current.json` selection. Preserve
it across deployments. Budget storage for the upload, safety backup, extracted
files and new database. Previous databases and installations are retained.
Separately managed gateways, tunnels, DNS and other external processes are
outside this switch. Keep independent copies of backups and their origin records.

## Consistency and verification limits

Online backups capture a PostgreSQL snapshot and transactional snapshots of
each local database. Independent stores/files are copied during the backup
window, not in one cross-system transaction. Stop the backend and integration
workers before backup when a single quiescent checkpoint is required.
In-flight connections and remote multipart uploads may need reconnection/retry.
External Telegram/Google services, LAN equipment and the host OS are not cloned.

`verified` checks integrity and coverage, not whether every individual snapshot
has been booted. The manifest records `restore_tested: false`. Regression tests
restore an isolated PostgreSQL cluster, preserve active-work fixture data and
sequence continuation, compare the current schema's later security rules and
function bodies, and check SQLite WAL, LMDB, R2 and damaged archive handling.

```sh
cargo build --locked --bin mini_rs_backup_state --bin mini_rs_migrate
python3 -m unittest discover -s tools/db -p 'test_recovery*.py' -v
cargo test --locked --lib core::backup_doctor
cargo test --locked --bin mini_rs_backup_state
```
