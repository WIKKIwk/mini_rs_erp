# Accord MES Backend

`mini_rs_erp` is the backend of the Accord Manufacturing Execution System (MES).
It manages production orders, equipment queues, material movements, and product
traceability for printing, lamination, and cutting operations. The
[Accord Mobile V2](https://github.com/WIKKIwk/accord_mobile_v2) application
provides the operator and administrative interface.

## Functional Scope

| Area | Capabilities |
| --- | --- |
| Production planning | Order calculations, production routes, equipment assignment, and queue sequencing. |
| Shop floor execution | Operator work sessions, start/pause/resume/complete actions, and production metrics. |
| Traceability | QR identification, work in progress (WIP), stage lineage, pallet tracking, and finished goods receiving. |
| Material management | Raw material inventory, order assignments, scan validation, preparation receipts, and consumption. |
| Tooling | Mold inventory, storage locations, checkout, return, and transfers. |
| Warehouse operations | Supplier receipts, stock movements, customer dispatch, and delivery confirmation. |
| Administration | Users, roles, capabilities, catalogs, activity records, system monitoring, and database backup operations. |

Integrations include GScale/RPS weighing and label printing, internal messaging,
Firebase push notifications, Telegram workflows, and Android update distribution.

When a preparation master starts a receipt from a screw formula, the RPS batch
captures the server's complete recipe, including its variant identity, screw
shares and ingredient percentages. The frozen copy travels in
`order_assignment.preparation_formula` in the batch and each GScale receipt's
`payload_json`; stock and the receipt event also retain `preparation_formula`.
Later formula edits or deletion do not change earlier roll recipes. Batch
history exposes the saved copy to the mobile Print history details. These fields
use the existing JSONB storage and require no additional database migration.

The preparation master's production journal groups confirmed roll output by
order. Its paged reads are `/v1/mobile/preparation/production/orders`,
`/v1/mobile/preparation/production/order?order_id=...`, and
`/v1/mobile/preparation/production/batch?batch_id=...`. Each read is restricted
to the authenticated master's production history, including completed orders.
Original receipt events and frozen recipe snapshots remain authoritative after
stock corrections or formula changes. Apply migration
`0177_preparation_production_journal_index` before deploying this journal's
backend; it indexes the owner's submitted receipts for periodic refreshes.

## Architecture

The service is implemented in Rust using Axum, Tokio, and SQLx.

- PostgreSQL is required and stores authoritative production and inventory state.
- Domain services validate operations and persist changes through store interfaces.
- LMDB stores supporting local state, including sessions and profile preferences.
- Access is controlled by bearer sessions, roles, capabilities, and resource assignments.
- Production actions record work sessions, progress events, and WIP batch history.

The mobile API retains the `/v1/mobile/*` namespace. Current endpoint definitions
are maintained in [the HTTP router](src/http/router), and the versioned database
schema is maintained in [PostgreSQL migrations](migrations/postgres).

### Sample labels and backup recovery

Deploy the mobile reader that accepts both label formats before switching
the API. Pause sample creation while applying `0276_sample_qr_codes` and
switching to the matching server. After restoring an older backup, apply
pending migrations before accepting writes.

New labels use `OTK-<id>-<UUID>` or `QA-<id>-<UUID>` with 32 uppercase hex
digits for the UUID. Use the entire returned `qr` for lookups and reprints.
Existing numeric labels keep their original codes. A label missing from the
backup returns 404 even if its number is assigned to another record.

When both sample tables are present, `tools/db/restore_postgres.sh` keeps
each counter at least as high as before the restore. An empty destination
has no previous counters. In that case numbers may repeat and the UUID
distinguishes new labels. Test both paths with `node tests/sample_qr_restore.cjs`
using the PGlite setup in `tests/otk_sample_orders.cjs`.

### OTK quality samples

Apply migration `0273_otk_samples` before enabling the OTK workspace. An admin
creates an `otk` system user and issues an access code with prefix `89`.
The workspace requires `otk.access`.

- `GET /v1/mobile/otk/orders` accepts `q`, `apparatus` and `offset`.
  With `with_samples=true`, it returns one card per sampled `order_id`, newest
  sample first. The machine filter matches sampled stages. Each card includes
  the order's total `sample_count`. Pagination applies to orders.
- `POST /v1/mobile/otk/samples` takes `order_id`, `stage_node_id`, `apparatus`,
  `request_id` and an optional `roll_qr`. Reuse the same request ID after an
  interrupted write. Each new physical sample needs a new ID.
- `GET /v1/mobile/otk/lookup?qr=...` reads a sample or identifies a production
  roll. A sample QR identifies the original record even after production moves on.
- `GET /v1/mobile/otk/samples` accepts `order_id` and `before` for history.
  Each sample includes the machine's current `operation` when available. Use
  the stage node and map alternative group to distinguish repeated operations.
  Admin reads require an order ID. Only OTK can create samples.

Sampling leaves the queue, stock and worker output unchanged. Reprint the
saved QR from history if the printer fails.

### Finished product samples for qolipchi

Migration `0275_qolip_samples` adds a separate sample history for finished
products. All four operations require the `qolipchi` role, `qolip.manage`
and an assigned warehouse. The client selects the warehouse when several are
available. History and QR lookups use the current warehouse assignments.

- `GET /v1/mobile/qolip/samples/products` accepts `q`, `offset` and
  `with_samples`. The default list includes products awaiting their first mold.
  Set `with_samples=true` for history ordered by the latest sample.
- `POST /v1/mobile/qolip/samples` accepts `item_code`, `warehouse` and
  `request_id`. Retry the same physical sample with the same request ID.
  Each new sample gets its own `QA-` QR and a snapshot of the original label.
- `GET /v1/mobile/qolip/samples` accepts `item_code` and optional `before`.
- `GET /v1/mobile/qolip/samples/lookup?qr=...` returns the original label
  for reprinting. Printing leaves the sample count unchanged.

### Employee phone and password

Apply migration `0268_personal_login_codes` before starting this version.
`PUT /v1/mobile/profile/credentials` accepts the employee's bearer token,
current `code`, and a new `phone`, `new_code`, or both. Send the full numeric
code with the existing two-digit role prefix followed by 6–16 digits.
The employee ID comes only from the session. This applies to numeric employee
roles including preparation workers. Directory phones keep the existing
per-role uniqueness rules. No SMS verification is performed.

A successful change returns the normal login response with a replacement
session. Replace the saved session under the same account ID. Previous
sessions are revoked. Self-chosen codes are hash-only. An administrator can
regenerate a code. Wrong current code returns 403, invalid input 400,
duplicate phone or concurrent change 409, and rate limiting 429. If the
response is lost or reports `credentials_saved_sign_in`, try signing in
with the new credentials before making another change.

### Opening WIP cancellation audit

Apply migration `0274_opening_wip_cancel_audit` with the ERP release.
Update V2 together with ERP. Older clients that send only the batch ID
cannot cancel until updated. Existing voids have no new audit record.

`DELETE /v1/mobile/admin/production-maps/opening-wip?batch_id=...` requires
an authenticated admin or authorized brigader, an `Idempotency-Key` and
a JSON body. The body must include the displayed `order_id`, `qr_payload`,
`confirmed: true`, a nonblank `reason` of up to 500 characters and
`source` (`long_press` for V2, `api` for a direct caller). The batch ID
can also be provided in JSON. If both IDs are present, they must match.
Send `X-Accord-Device` as for login. Confirmation and source are client
statements. The session, account, device alias and network peer are
resolved on the server. A proxy address may appear as the peer.

The first waiting-to-void transition and its audit event commit together.
A repeat for a void roll leaves its original event unchanged. A request ID
cannot cancel another roll in the same session. After a lost response,
reload the list and audit to check the outcome. No automatic DELETE retry.

Admins with `admin.access` can read up to 100 events at a time via
`GET /v1/mobile/admin/production-maps/opening-wip/audit`. For older events
pass `before` equal to the last returned `sequence`. Times in `created_at`
are Unix seconds. The audit keeps the device name at cancellation time
even after a rename, sign-out or emergency order reset.

### Admin devices and sessions

Phone and Google login accept the optional `X-Accord-Device` header. Encode a
UTF-8 JSON object with `id`, `model`, `os` and `app_version` as unpadded
base64url. The installation ID is a client hint for grouping and naming.
It grants no access. The IP is the TCP peer, which may be a proxy.

`GET /v1/mobile/auth/devices` returns the signed-in admin's active sessions.
`POST` to the same URL accepts one JSON action and returns the updated
`sessions` and `current_revoked`. Use the opaque identifiers from the list.

| Action | Fields | Effect |
| --- | --- | --- |
| `rename` | `device_id`, `name` | Save a name of 1–64 characters for this account and installation |
| `revoke_session` | `session_id` | End one login |
| `revoke_device` | `device_id` | End every login on that installation |
| `revoke_others` | | Keep the current installation, or just this login when its ID is unknown |
| `revoke_all` | | End all logins including the caller |

The PostgreSQL-backed admin must sign in again after upgrading from sessions
without credential versions. Resetting the admin code invalidates previous
versions on bearer, ticket and live session checks. Update V2 as well so
clients do not automatically sign in again with saved admin credentials.
Device names are stored alongside local sessions and survive sign-out.
Reinstalling the app or clearing local data may change the installation ID.

### Optional Google sign-in

Apply migration `0267_google_account_links` and set `GOOGLE_WEB_CLIENT_ID`
to the OAuth Web client ID shared with the mobile build. Leave it unset
to disable Google sign-in. The phone and access code endpoint works independently.
The service fetches Google's public signing keys over HTTPS and verifies ID
tokens locally. No OAuth client secret or Firebase Admin key is required.

- `GET /v1/mobile/profile/google` returns the current account's email and link revision.
- `PUT /v1/mobile/profile/google` requires a bearer session and the current access
  `code`. Send `action=link` with `id_token` to link. Send the displayed `revision`
  to replace an existing link or to remove it with `action=unlink`. Refresh on HTTP 409.
- `POST /v1/mobile/auth/google` accepts `id_token`. A single match returns the
  regular login response plus `google_link_id`. Multiple matches return `profiles`
  without a session. Repeat the request with the selected `link_id`.
  An unknown Google subject cannot create a profile.

Each role and employee ID must be linked separately. An employee changing their
own credentials retains a valid binding. An administrator resetting the code
invalidates the binding. After an administrator changes the phone, sign in
with the current phone and code to link again. Removing a link prevents future
Google logins. Existing ERP sessions follow the usual session policy.

### Resuming a paused order

When the worker chooses Resume, send the displayed queue control's
`pause_id` and a stable `operation_id` to `queue-action`. Reuse both on
retries. A previously applied operation returns `resume_result: already_applied`
with its original receipt and current queue state. A newer pause stays paused.
If the pause changed before the first delivery, the server returns HTTP 409.
Refresh the control and require a new tap before sending a different pause ID.
Update mobile clients before enforcing this contract on the server.

### Cutting net weight control

Apply migration `0271_rezka_net_settings` before starting this build.
Only the admin role can read or change the global setting through
`GET` or `PUT /v1/mobile/admin/production-maps/rezka-net-settings`.
The PUT body is `{"strict":true}` or `{"strict":false}`. The default is false.

For a new cutting output above the measured input, strict mode returns
`409 rezka_net_limit_exceeded`. Warning mode returns
`409 rezka_net_confirmation_required` with `wip_balance` and saves nothing.
Show the operator the weights and, only after explicit confirmation, resubmit
the same queue action with `rezka_net_confirmation` set to
`wip_balance.confirmation_id`. Keep the original operation and cycle IDs.
The server checks the current policy and balance at commit and records accepted
overruns in `mini_queue_action_events.payload_json.rezka_net_overrun`.
Clients without the confirmation dialog cannot approve excess output.
Input scanning, corrections, transfers and lamination length limits remain enforced.

### Retrying roll output

For a whole roll on a print, lamination or cutting machine, capture
`roll_cycle_id` from the order's active queue control when opening the form.
Send it and a stable `operation_id` with `pause`, `detach_roll` or
`roll_complete`. Keep both IDs on retries, including after a lost response.
A matching retry returns `roll_result: already_saved` with the original
`roll_receipt` and current state, without dispatching another label. On a
cycle or operation conflict (HTTP 409), refresh the controls and check the
saved output before entering a new roll. Never retarget an old submission
to a fresh cycle. Update clients before enabling the server requirement.

Individual cutting frames still use `rezka_output_cycle` and
`rezka_record_frame_index`. Equal measurements at distinct indices are
separate outputs.

### Sales manager workspace

`sales_manager` is a system user role with a unique `sales_manager_...` identity
and a numeric access code starting with `92`. It uses the existing planning APIs
to create orders, read the full work map, edit order details and edit map layouts.
It can create customers and finished products, including finished-product
subgroups. Queue moves, operational order controls, stock operations, printing
and other user administration are denied by the API. Customer and item writes
are limited to creation. Migration `0172_sales_manager` enables the new user role.

### Qolip catalog paging

`GET /v1/mobile/qolip/products/page?limit=200` returns distinct products as
`items: [{id, name, order_image_order_id}]`, with `has_more` and `next_cursor`.
Pass `cursor` for the next page and `q` to search the catalog on the server. A page
contains at most 200 products, regardless of how many molds each product has. Image references
are looked up once per page; thumbnails load independently of mold details.

`GET /v1/mobile/qolip/products/detail?id=...` returns the selected product's
complete mold details, current use status, and image reference. Both reads
enforce the current user's capabilities and warehouse assignments.

Qolip product writes return `catalog_delta: {upserts, removed_ids}` scoped to
the caller's visible inventory. Upserts include the affected product's current
molds, so a successful local write updates cached names and opened details
without a list refresh. An unavailable optional post-write read returns
`catalog_delta: {reset: true}` rather than reporting the committed write as failed.
The mobile client prepares the first 200 names after Qolipchi login and retains
name pages, clicked details and scroll position for the current account and
warehouse permissions. These catalog reads use no stream or polling loop.

### Paddon WIP transfers

`POST /v1/mobile/admin/production-maps/paddons/items/transfer` accepts
`{"source_code":"00001","target_code":"00002","progress_batch_ids":["batch-id"]}`.
Administrators and workers assigned to cutting equipment with queue management
access can move selected WIPs in one PostgreSQL transaction. Both paddons must
be visible, unlocked, and unreceived. Workers need free movement permission to
move another worker's paddon contents; visibility alone does not grant it.
Only waiting, unreceived WIPs still assigned to the named source can move.
All selected items move together or none move. Membership history records the
authenticated actor; WIP identity, quantities, and lineage remain intact.
Free movement also requires unlocked paddons on the legacy add/remove routes.

A worker assigned to several cutting machines can move WIPs between those
machines' paddons, or reattach an unassigned roll to another assigned machine's
paddon. The API validates both container workspaces and every roll's original
producing machine against the worker's current cutting assignments. The roll's
producer, worker, session, QR and quantities remain unchanged; the paddon's
apparatus identifies the workspace managing the container. Visibility,
ownership, free movement, seal and warehouse receipt restrictions still apply.

### Named combo production

A named combo is a planning catalog identity in the `Kombo` finished-product
subgroup. Its ordered component SKUs remain the finished outputs. Combo masters
have immutable layout revisions; each revision has its own catalog code and
tooling assignment. Changing only the order quantity reuses the revision.
Changing the layout, artwork or printing specification creates a new revision
whose molds must be assigned explicitly. Existing orders retain their revision.

`POST /v1/mobile/admin/combos` accepts `name`, an optional existing `combo_id`,
and a Calculate `template`. It atomically saves the catalog item, customer link
and revision and returns `combo`. Repeating the same save reuses the revision.
`GET /v1/mobile/admin/combos?item_code=...` reads the exact revision. Tooling-only
readers receive the physical layout without private calculation fields.

Order templates and maps carry an optional `combo` reference. The server checks
that reference against its stored revision before accepting an order. Named
combos use their own molds; existing unnamed multi-product orders retain their
common-set policy. Missing combo tooling blocks printing with
`combo_qolip_required`. Cutting and warehouse receipt retain each component's
SKU and QR lineage. Combo catalog codes cannot be received as finished stock.

Migration `0169_combo_catalog` adds these records and stock guards without
rewriting existing orders or mold assignments.

## Setup

Requirements:

- Rust and Cargo with Rust 2024 edition support.
- A PostgreSQL database and suitable runtime and migration credentials.
- Persistent storage for local state, uploaded files, and encryption keys.

Run commands from the repository root. Configure these variables through the
process environment; the server also loads a local `.env` file.

| Variable | Purpose |
| --- | --- |
| `MINI_ERP_DATABASE_URL` | Required PostgreSQL connection URL for the application. |
| `MINI_ERP_MIGRATION_DATABASE_URL` | Optional schema management connection URL; defaults to the application URL. |
| `MOBILE_API_ADDR` | HTTP bind address; defaults to `0.0.0.0:8081`. |

Apply the migration set with the database URLs exported in the process environment:

```bash
make db-migrate
```

Complete the required [account credential initialization](docs/auth-credential-migration.md)
before starting the server. Account access codes are managed in PostgreSQL;
runtime login does not use password values from `.env`.

Start the development server:

```bash
cargo run --bin mini_rs_erp
```

Check HTTP availability:

```bash
curl http://127.0.0.1:8081/healthz
```

The expected response is `{"ok":true}`.

Build and run the release executable:

```bash
cargo build --release --locked \
  --bin mini_rs_erp --bin mini_rs_migrate --bin mini_rs_backup_state
./target/release/mini_rs_erp
```

Deploy the API behind HTTPS. Preserve the database, local state, uploaded files,
and encryption keys across deployments and include them in recovery procedures.
Encryption key requirements are documented in [account code storage](docs/admin-access-codes.md).
Keychain-managed Mac installations use the [Mac runtime procedure](docs/macos-postgres-access.md).
Backups include the database, local state, configuration, keys and source in one
archive. See [full backend recovery](docs/full-recovery-backups.md) for helper
builds, verification and offline restoration.

## Verification

Contract verification requires Python 3 and `uv` in addition to the Rust toolchain.

```bash
cargo fmt --check
make verify
cargo clippy --locked --bins
```

`make verify` checks HTTP contracts against the actual Axum router. Domain and
PostgreSQL behavior also have focused Rust test suites.

## Repository Structure

| Path | Responsibility |
| --- | --- |
| `src/core/` | Domain models, services, validation, and store interfaces. |
| `src/db/` | PostgreSQL repositories and persistence operations. |
| `src/http/` | HTTP routing, authentication checks, and request handlers. |
| `src/app.rs`, `src/main.rs` | Service composition and startup. |
| `crates/` | Shared domain components and the gateway package. |
| `migrations/postgres/` | Versioned database schema changes. |
| `tools/` | Verification, database maintenance, and deployment tooling. |

## Documentation

- [Algorithmic System Doctor and resource protection](docs/system-doctor.md)
- [WIP route continuity](docs/wip-route-continuity.md)
- [Lamination remainder labels](docs/lamination-remainder-labels.md)
- [Warehouse QR receiving](docs/warehouse-qr-preview.md)
- [Production output chart API](docs/production-output-stats.md)
- [Production report files](docs/production-report.md)

## License

[Apache License 2.0](LICENSE).

### Preparation worker queues

| Worker | GET baseline | Private WebSocket |
| --- | --- | --- |
| Large and small cutters, Metalayzer | `/v1/mobile/raw-material-split/snapshot` | `/v1/mobile/raw-material-split/live` |
| Main preparation machine | `/v1/mobile/preparation/cutting/queue` | `/v1/mobile/preparation/cutting/live` |

Send the same `queue_limit` (5, 10, 20, 50 or 0 for all), optional
`queue_search` and optional cutter or Metalayzer `warehouse` on both reads. Request a
private ticket for the socket path and supply the last applied `epoch`,
`scope` and `rev`. Worker `state_delta_v2` patches `queue`, `history` and
`sequences`. Keys are stock and split IDs for cutters and stringified job IDs
for the main machine. Metalayzer uses stock IDs in both lists. On a gap
or scope change read a fresh baseline.

Migration 0250 allows the master to add a `metalayzer_machine` in apparatus
settings and assign its `apparatus_id` to a preparation worker with
`apparatus=metalayzer`. The active assignment grants access to the master's
warehouses. Use `GET /v1/mobile/metalayzer/material?barcode=…` for lookup and
`POST /v1/mobile/metalayzer/complete` with a JSON `barcode` to mark the roll.
The response includes `stock_id`, quantity, unit and `is_metalayzer`. Marking
is idempotent and does not consume stock. Existing standalone accounts retain
their own warehouse grants and paginated history.

The master work map keeps its existing protocol. Migration 0247 adds
commit topics to distinguish warehouse stock and unrelated inventory changes.

### Director Qadoq

A Director with `director.access` loads the Brigader workspace grants from
`GET /v1/mobile/director/qadoq`. Send `x-director-workspace: qadoq` with
Brigader requests using the Director's bearer token. Director pages and
account requests keep their ordinary headers. The server checks the Director
grant and the Brigader route and capability rules on each scoped request.
Preparation workspace headers cannot be combined with Qadoq.

For live updates, send the same header to `POST /v1/mobile/auth/live-ticket`
and include `workspace_qadoq=true` on the WebSocket URL. Tickets are bound
to the path, workspace and issuing session.

### Preparation material assignments

Deploy migration 0265 with this ERP version. It archives legacy manual links
in `mini_preparation_legacy_material_assignments` and rebuilds active access
from non-archived production sections. A master with no active section has
no assigned material families. Historical operations are retained.

Only a Director can change assignments via `POST /v1/mobile/director/sections`.
Masters see the union of their sections. Director requests in a preparation
workspace use only the selected section. The admin endpoint
`GET /v1/mobile/admin/preparation/responsibilities?principal_ref=...` is
read-only. Its former POST and DELETE methods return 405.

### Preparation master Opening WIP

Apply migration 0261 before enabling the new feed. A master with preparation
access reads `GET /v1/mobile/preparation/opening-wip` for a snapshot. Connect
with a private ticket to `/v1/mobile/preparation/opening-wip/live`. Both reads
accept the last applied `cursor`. Store the cursor and page together, scoped
to the server, account and permissions.

PostgreSQL records changes in the writing transaction. After a disconnect the
server replays committed changes since the cursor and merges repeated edits
into the final visible state. A known cursor yields `unchanged` or a `delta`
with `base_cursor`. For each changed list, merge `upserts` by `sync_id` and
retain the sequence given by `ids` or the DeltaSync `edit`. Replace warehouses
when present. Ignore duplicate cursors. If the base or sequence mismatches,
reconnect without a cursor. Server restarts, eviction and expired journal
history also cause a fresh snapshot. A cached page cannot authorize a receipt.
