# Incremental queue events and order run sessions

## Method

Release ERP `71cce79d` (migration 254) and `b841f07b` (migration 255)
ran with V2 `f5af440e` on a private loopback PostgreSQL cluster with 520
maps. A V2 widget and three groups of 333 V2 streams shared one
admin identity and a nine-order search on a 246-order queue. A separate
V2 worker performed QR Start and Cancel Start on opening WIP. Each wave
discarded one warm-up pair, then measured ten pairs with barriers
between actions. The same release process served all three waves in
each series. Wave 3 targeted the next periodic reconciliation.

The main comparison uses identical startup steps before connecting
clients. A separate candidate series loaded the full admin and worker
views first and shared some machine time with regression tests.
[Aggregate results](history.json) label the control `before`, the
matching candidate `matched` and the additional candidate `after`.
Part of the third control overlapped compilation. Treat the latency
figures as local observations.
Timing arrays are median, nearest-rank p95 and maximum in ms. These
local results cover 1,000 subscriptions to one shared view.

## SQL profile

On a warmed clone after the first control wave, EXPLAIN ANALYZE with
buffers and node timing disabled showed two sequential scans of
9,317 queue events and a sort for the latest event per stage. Using
the existing indexes for a single changed order avoided those scans.
The median of five executions after warm-up was 10.151 ms for 520 IDs
and 0.047 ms for that order. The session query went from a scan of
426 rows to an indexed read for one order (0.263 to 0.008 ms).
These plan probes exclude result transfer and client decoding.

| Metric | Before 1 | Before 2 | Before 3 | Matched 1 | Matched 2 | Matched 3 |
|---|---:|---:|---:|---:|---:|---:|
| Event rows | 8,060 | 8,060 | 8,060 | 40 | 40 | 40 |
| Session rows | 8,470 | 8,470 | 8,470 | 30 | 30 | 30 |
| Journal rows | 0 | 0 | 0 | 40 | 40 | 40 |
| Event SQL, ms | 212.92 | 218.03 | 227.17 | 4.40 | 4.84 | 5.33 |
| Session SQL, ms | 55.89 | 55.72 | 63.21 | 0.93 | 0.88 | 0.82 |
| History journal, ms | 0.00 | 0.00 | 0.00 | 1.05 | 1.04 | 1.50 |
| Combined, ms | 268.81 | 273.75 | 290.38 | 6.38 | 6.76 | 7.66 |
| All history reads, ms | 275.18 | 281.67 | 300.13 | 23.67 | 25.13 | 27.33 |
| Total SQL, ms | 468.4 | 482.6 | 513.7 | 229.6 | 214.3 | 222.5 |
| Total SQL calls | 2,699 | 2,698 | 2,735 | 2,799 | 2,818 | 2,775 |
| Account queries | 669 | 668 | 692 | 651 | 671 | 615 |
| CPU seconds | 2.60 | 2.59 | 2.80 | 2.54 | 2.54 | 2.54 |
| Peak RSS, MiB | 475.39 | 543.00 | 566.33 | 479.52 | 549.83 | 570.72 |
| Active heap, MiB | 497.45 | 496.54 | 496.23 | 502.11 | 500.84 | 500.33 |
| Closed heap, MiB | 125.75 | 124.62 | 124.78 | 130.17 | 128.94 | 129.07 |
| V2 application p95, ms | 164.6 | 160.2 | 171.7 | 163.8 | 151.7 | 153.2 |
| Start notify to decode, median ms | 89.7 | 76.2 | 97.9 | 94.9 | 87.1 | 80.0 |
| Cancel notify to decode, median ms | 88.4 | 77.3 | 96.9 | 93.7 | 84.3 | 82.4 |
| Delta JSON bytes | 37,570,000 | 37,580,000 | 37,580,000 | 37,568,000 | 37,580,000 | 37,580,000 |

Mean per wave across the three runs

- Combined SQL time in ms 277.64 to 6.93 (-97.5%).
- All SQL time in ms 488.20 to 222.15 (-54.5%).
- SQL calls 2710.67 to 2797.33 (+3.2%).
- V2 application p95 in ms 165.52 to 156.21 (-5.6%).
- ERP CPU seconds 2.66 to 2.54 (-4.6%).
- Peak RSS in MiB 528.24 to 533.36 (+1.0%).

The two targeted reads are the latest-event plus latest-freeze
projection and the ordered session history for a set of order IDs.
The combined time includes the new visibility probes. The wider history
group also includes other statements that read either table. SQL timings
come from ERP-role pg_stat_statements deltas, not application wall time.
The wider counter sample brackets the timed interval and can include
a few extra calls. Total SQL time also includes the write statements
that fire the journal triggers. The 40 visibility probes and transaction
boundaries add calls. Account batching and background polling also vary.

## Consistency and memory

Migration `0255_queue_history_changes` journals the source and affected
order IDs in the writer transaction, including both IDs for moves.
A truncate marker, expired cursor or more than 2,048 changes causes
a fresh read. Readers compare transaction visibility and reload complete
histories in a repeatable-read transaction. Each source retains at most
one baseline per store. Event and session caches bypass requests with
fewer than two or more than 4,096 IDs and skip publishing results
above 8,192 rows. These are row limits, not a byte ceiling. Pinned
readers use the original query. Access checks, queue controls, audit
history and chronological tie-breakers are unchanged.

Matched active heap was 4.1 to 4.7 MiB higher. Third-wave peak RSS
was 570.72 MiB versus 566.33 MiB, still well below the 753.44 MiB
[pre-optimization RAM run](ram.md). Opening all views before the
additional candidate series raised active heap to about 520 MiB.
That series is included separately to avoid mixing scopes.

Migration 255 must be paired with the new server. The old executable
refused to start against the new schema. For the final comparison a
separate disposable database copied the final test data and removed
only the objects and migration entry added by 255. The original
temporary benchmark database stayed at 255.

## Verification

233 distinct ERP tests passed. PostgreSQL comparison against uncached
reads covered empty results, simultaneous freeze and resume timestamps,
out-of-order commits, rollback, moves, deletion, scope changes and
truncate. All 180,000 measured deliveries across the nine waves passed
revision and state checks. The worker stayed authorized for the opening WIP actions.
The queue returned to pending and WIP to waiting. On identical data,
the admin search and list, worker queue (35 maps, 288 controls) and
full admin view (520 maps, 2,127 controls) matched after excluding
top-level cursors, epochs and revisions.
