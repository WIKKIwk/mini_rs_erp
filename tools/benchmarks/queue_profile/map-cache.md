# Incremental PostgreSQL map reads

The control uses ERP `e1e2fd5b` from the [incremental stage snapshot](incremental.md).
The candidate adds migration `0254_map_payload_versions` (`b4976033`) and
the PostgreSQL reader at `d034a5b5`. V2 stayed at `f5af440e`.

## Consistency

* Existing rows start at version zero. Insert, replacement or a change
  to the stored ID or JSON text assigns a fresh sequence value. Even a
  delete followed by an insert under the same ID gets a new token.
  Versions are equality keys per stored ID. They do not encode commit order.
* PostgreSQL still selects and sorts the IDs and versions at each read.
  Deleted orders disappear, reordered orders move and node-index changes
  alter membership immediately. The reader fetches JSON for missing or
  mismatched entries in one query in the same repeatable-read transaction.
  Neither a timestamp nor delivery of a notification proves a cache hit.
* The list and order-peer decoders each have a FIFO cache of up to 4,096
  entries per store group. Cold, evicted or previously unseen rows need a
  payload read. Read-only page sessions share these entries within the same
  database. A writable outer transaction cannot publish its private state.
  Membership, permissions and action validation remain live. Single-map
  reads and row locks on the write path remain direct PostgreSQL operations.
* Deploy migration 254 before the new ERP reader. Only the isolated
  database was migrated during testing.

## Local comparison

One temporary PostgreSQL cluster restored a backup with 520 maps. A
release ERP with a 16-connection pool served one worker and 1,000
authenticated V2 streams on the same admin search (nine orders from
a 246-order queue). One Flutter widget rendered the row and three more
Flutter processes each ran 333 reducers. Each run discarded a warm-up
pair and measured ten consecutive pairs of Start by opening WIP QR and
Cancel Start. A and B used the same candidate process.

Notification timing starts at an independent PostgreSQL listener and
ends at main client decode. V2 method timings start at the worker call.
Action rows are medians. Application p95 and maximum span all 20,000
timed deliveries per run. [Aggregate data](map-cache.json) gives median,
nearest-rank p95 and maximum in milliseconds for timing arrays.

| Metric | Incremental stage | Map cache A | Map cache B |
|---|---:|---:|---:|
| Start notification to decode, ms | 124.4 | 90.4 | 83.9 |
| Cancel Start notification to decode, ms | 127.2 | 93.1 | 99.5 |
| Start method to frame, ms | 175.2 | 128.6 | 121.9 |
| Cancel Start method to frame, ms | 144.1 | 110.4 | 112.8 |
| Start HTTP, ms | 162.6 | 147.5 | 129.4 |
| Cancel Start HTTP, ms | 14.9 | 13.2 | 9.1 |
| All applied p95, ms | 213.6 | 198.5 | 179.8 |
| Latest application, ms | 246.2 | 235.9 | 200.3 |
| ERP CPU time, s | 4.69 | 4.13 | 4.11 |
| ERP CPU, one core % | 111.4 | 108.6 | 111.8 |
| ERP peak RSS, MiB | 622.7 | 622.2 | 721.6 |
| ERP SQL calls | 43,768 | 42,197 | 42,195 |
| ERP SQL execution, ms | 1,140.2 | 813.3 | 776.3 |
| Account checks | 40,160 | 40,160 | 40,160 |
| Batch journal reads | 20 | 20 | 20 |
| Map JSON rows returned | 25,810 | 100 | 100 |
| Map queries including index, ms | 336.5 | 32.7 | 31.2 |
| Map index rows | 0 | 25,710 | 25,710 |
| Delta JSON bytes | 37,570,000 | 37,568,000 | 37,580,000 |
| Revision steps per action | 1 | 1 | 1 |
| Verified deliveries | 20,000 | 20,000 | 20,000 |

## Interpretation

Both status-only runs read zero map payloads through the warmed list
cache. PostgreSQL returned 25,710 lightweight ID/version rows across 50
queries. The 100 remaining JSON rows were single-ID reads (90 ordinary
and 10 with a row lock). The earlier map JSON counter therefore fell
99.6%. It counts rows returned by the matching map SELECTs, including
the new payload query. It does not count all statements mentioning
a JSON column or measure network bytes. The peer query did not run
during these timed intervals.

Map query execution including metadata fell 90.3% and 90.7%. Total
SQL execution fell 28.7% and 31.9%. The SQL totals include other runtime
statements and background activity. Transaction management adds calls to
the map path. The change in overall call count cannot be attributed
solely to the cache. Delta traffic to V2 was essentially unchanged.

Start medians improved 27.3% and 32.5% over the fresh control. Cancel
Start improved 26.8% and 21.7%. End-to-end application p95 fell 7.1%
and 15.8%, and ERP CPU time fell 12.0% and 12.4%. The two previous
[stage snapshot runs](incremental.json) measured Start at 106.7 and
124.0 ms, Cancel Start at 114.5 and 126.3 ms and p95 at 218.3 and
207.5 ms. Peak RSS was similar on A. B began its timed interval at
721.2 MiB, compared with 620.4 MiB on the fresh control. Peak process
memory includes allocations retained across client reconnects.

This warm, single-writer loopback benchmark changes queue state. All
520 maps retained their initial payload version. The edit tests below
measure cache misses separately. These runs do not measure simultaneous
map editing, distinct user scopes or physical devices.

## Verification

* A rollback-only migration check on the isolated backup covered initial
  versions, runtime permissions, metadata-only writes and JSON numbers
  with different textual representations.
* 129 focused tests passed. A separate 15-test PostgreSQL run included
  the three skipped tests and reran the new cache checks. Tests compare
  against fresh reads after rollback, out-of-order commits, same-time
  edits, removal, ID reuse, scope changes and overlapping page readers.
  A single changed row among two maps fetched one payload. Deleting one
  fetched none. Reinserting it fetched one.
* Before and after the upgrade, the admin list, search, worker queue
  (35 maps, 288 controls) and full snapshot (520 maps, 2,127 controls)
  matched on the same data. A second comparison after both timed runs
  matched the warm candidate against a freshly restarted candidate.
  Only top-level epoch, version, revision and cursor metadata was excluded.
* All 60,000 timed deliveries had the expected state and revision. Each
  action advanced one revision. Each run ended with the order pending
  and opening WIP waiting. The temporary services were stopped.
