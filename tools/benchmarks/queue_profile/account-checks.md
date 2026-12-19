# PostgreSQL account checks during live queue delivery

ERP `d034a5b5` from the [map cache comparison](map-cache.md) is the
control. ERP `a89e6f5d` adds batching for checks of whether an account
is active. Both releases used V2 `f5af440e` and migration 254.

## Authorization boundary

* Each connection still validates its own issuing session, expiry,
  principal, role, route capability and scope. The idle and outgoing
  WebSocket checks remain in place. Each check asks for current state.
* The PostgreSQL store groups up to 1,024 pending checks and requests
  one row per distinct, trimmed account reference. It closes the batch
  before starting the SQL statement. A check arriving during or after
  the query always needs a separate read. There is no TTL or stored
  authorization decision. No credential hash is needed by this query.
* The read preserves the existing default for a directory identity
  without a state row. Only an explicit database miss uses that default.
  A blocked or removed account is inactive. Bad state, a failed query
  or a lost response cannot authorize a caller. Role grants remain
  separate even when two sessions share an account.

## Comparison with 1,000 V2 connections

One temporary PostgreSQL cluster restored a backup with 520 maps.
A release ERP with a 16-connection pool served one worker and 1,000 V2
subscriptions to the same admin account and nine-order search in a
246-order queue. A Flutter widget rendered the main row. Three additional
Flutter processes each ran 333 authenticated streams and reducers.

Each run discarded a warm-up pair and measured ten pairs of opening WIP
QR Start and Cancel Start with barriers between actions. A and B used
the same candidate process. Notification time begins at an independent
PostgreSQL listener and ends at main client decode. Method timings begin
with the V2 call. Action rows are medians. Application p95 and maximum
cover 20,000 timed deliveries per run. [Aggregate timing arrays](account-checks.json)
give median, nearest-rank p95 and maximum in milliseconds.

| Metric | Map cache | Batched A | Batched B |
|---|---:|---:|---:|
| Start notification to decode, ms | 107.6 | 86.1 | 81.4 |
| Cancel Start notification to decode, ms | 107.3 | 84.8 | 78.8 |
| Start method to frame, ms | 145.1 | 123.7 | 115.9 |
| Cancel Start method to frame, ms | 120.6 | 104.2 | 92.5 |
| Start HTTP, ms | 138.1 | 136.9 | 132.7 |
| Cancel Start HTTP, ms | 10.3 | 10.3 | 9.8 |
| All applied p95, ms | 194.8 | 174.4 | 155.5 |
| Latest application, ms | 223.3 | 202.0 | 172.1 |
| ERP CPU time, s | 4.12 | 2.66 | 2.58 |
| ERP CPU, one core % | 107.2 | 75.8 | 80.6 |
| ERP peak RSS, MiB | 626.3 | 624.8 | 726.5 |
| ERP SQL calls | 43,867 | 4,303 | 2,714 |
| ERP SQL execution, ms | 787.6 | 535.6 | 464.6 |
| Account SQL calls | 40,160 | 600 | 686 |
| Account SQL time, ms | 300.4 | 11.8 | 13.4 |
| Batched account SQL calls | 0 | 600 | 686 |
| Full account SQL calls | 40,160 | 0 | 0 |
| Batch journal reads | 20 | 20 | 20 |
| Map JSON rows returned | 100 | 100 | 100 |
| Delta JSON bytes | 37,570,000 | 37,568,000 | 37,580,000 |
| Revision steps per action | 1 | 1 | 1 |
| Verified deliveries | 20,000 | 20,000 | 20,000 |

SQL counters count physical database statements. Each socket still
performs its logical session and privilege checks. The account totals
include the original full account lookup and the new batch query.
Overall SQL time
includes concurrent runtime and background work. Traffic counts the
re-encoded V2 delta JSON. RSS includes memory held across reconnects.

## Results

The two runs reduced account SQL calls by 98.5% and 98.3% and account
SQL time by 96.1% and 95.5%. ERP CPU seconds fell 35.4% and 37.4%.
Across all runtime queries the reductions in SQL execution time were
32.0% and 41.0%. Run B also made fewer non-account SQL calls.
Batch sizes depend on scheduling and pool availability.

Median Start notification latency fell 19.9% and 24.3% versus the fresh
control. Cancel Start fell 21.0% and 26.6%. Application p95 improved
10.5% and 20.2%. The prior [map cache runs](map-cache.json) measured
90.4 and 83.9 ms for Start, 93.1 and 99.5 ms for Cancel Start, and
198.5 and 179.8 ms for application p95. Start overlaps that earlier
range. These are short, warm, single-writer loopback measurements.
They do not predict latency for 1,000 distinct accounts or devices.

Traffic was stable. Peak RSS was near the control in A and 16.0%
higher in B. B already used 726.3 MiB when its timed interval started.
This comparison cannot attribute that difference to validation alone.

## Verification

* 177 focused tests and a separate 26-test run passed, covering 200
  distinct tests. The second run included all four initially skipped
  checks. Cases include expiry, role removal, credential changes,
  session revocation, a closed pool, malformed and missing state, case
  sensitivity, overflow, cancellation and checks arriving after sealing.
* All 60,000 timed deliveries matched the expected state and revision.
  Each action advanced one revision. The final order was pending with
  opening WIP waiting. The admin list, search, worker queue (35 maps,
  288 controls) and full snapshot (520 maps, 2,127 controls) matched
  between releases on the same final data after excluding top-level
  epoch, version, revision and cursor metadata.
* In a separate test, 1,000 Dart WebSockets used two independent sessions
  of one admin account, 500 per session. After HTTP logout, the first 500
  closed without receiving the next frame. The other 500 received the
  V2 worker's Start delta. Setting the blocked flag in the isolated
  database then closed all remaining sockets without a Cancel Start
  frame. After restoring the account state, both old sessions were
  denied, a new login succeeded and the worker remained active.
* The temporary PostgreSQL and ERP services were stopped. No migration,
  production database access or V2 source change was needed.
