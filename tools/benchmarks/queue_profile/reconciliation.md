# Periodic order reconciliation during queue delivery

The [RAM profile](ram.md) had an unexplained increase from 2,703 to
4,366 SQL calls. With the same ERP binary (`5fb6717f`) and no V2 clients,
the default 30-second mini-order sync produced a repeatable burst.
ERP `71cce79d` keeps the same timer, map and template reads, and
selection order. Both used V2 `f5af440e` and a private PostgreSQL cluster
at migration 254 with 520 maps and 254 quick templates.

## Where the calls went

During an idle cycle, the original sink matched 208 orders and issued
208 each of BEGIN, advisory lock, snapshot FOR UPDATE, order upsert,
product delete, map link update and COMMIT, plus 210 product upserts.
That is 1,666 calls with **zero affected rows** in the four write groups.
Shared transaction commands are attributable here because the control
ran without worker traffic. The checks exclude the source reads and
unrelated polling. With worker traffic, the third control reproduced
the burst with the same 208 snapshot locks and 210 product upserts.

The optimized sink read the projections in **9 statements** across
chunks of up to 64 source maps, avoiding 99.46% of those 1,666 calls
on unchanged data. Each statement checks the private calculation,
header, numeric values, full product set and map link at one snapshot.
No per-order cache survives the batch. Missing private snapshots or
any differences use the original per-order transaction with its edit
lock and fresh snapshot read. A matching order still counts as synced.
The reduction depends on how many projections already match.

## V2 and ERP, 1,000 live subscriptions

Each release served three waves on a single process. A V2 widget and
three groups of 333 reducers used one admin identity and a nine-order
search on a 246-order queue. A worker performed QR Start and Cancel
Start on opening WIP. The measured interval includes ten pairs after
one warm-up pair. Waves 1 and 2 missed periodic reconciliation.
Wave 3 started shortly before the next template read on purpose.
The timer was left at its default. All 60,000 timed deliveries per
release passed revision and state checks.

| Metric | Before 1 | Before 2 | Before 3 | After 1 | After 2 | After 3 |
|---|---:|---:|---:|---:|---:|---:|
| SQL calls | 2,668 | 2,684 | 4,335 | 2,637 | 2,647 | 2,698 |
| SQL execution, ms | 468.0 | 463.2 | 467.8 | 518.9 | 493.0 | 489.1 |
| Account queries | 638 | 653 | 639 | 606 | 616 | 653 |
| Map JSON rows | 100 | 100 | 100 | 100 | 100 | 100 |
| CPU seconds | 2.60 | 2.61 | 2.62 | 2.70 | 2.62 | 2.65 |
| Peak RSS, MiB | 477.23 | 550.28 | 572.44 | 476.02 | 566.41 | 587.36 |
| Active heap, MiB | 497.77 | 496.64 | 496.71 | 497.86 | 496.60 | 495.99 |
| Closed heap, MiB | 125.85 | 124.76 | 124.80 | 125.94 | 124.70 | 124.74 |
| All applied p95, ms | 162.0 | 159.7 | 154.5 | 173.8 | 162.1 | 158.8 |
| Start notify to decode, median ms | 95.1 | 84.1 | 86.0 | 82.2 | 82.4 | 90.8 |
| Cancel notify to decode, median ms | 97.2 | 85.4 | 90.0 | 84.9 | 83.2 | 92.1 |
| Delta JSON bytes | 37,570,000 | 37,580,000 | 37,580,000 | 37,568,000 | 37,580,000 | 37,580,000 |

During the overlap SQL calls fell 37.8% from 4,335 to 2,698.
The other rounds show the usual variation in account batching and polling.

The snapshot reads and four write groups took 12.07 ms of SQL execution
in control wave 3. The nine batch checks took 3.82 ms in candidate wave 3.
These figures exclude locks and transaction control. Total SQL execution
increased by 21.3 ms. Statements reading queue events or run sessions
accounted for 274.0 versus 290.2 ms. The active heap stayed near 496 MiB,
while peak RSS increased 14.92 MiB compared with the immediate control.
This is still below the 753.44 MiB third wave before the RAM changes.
The third optimized wave had 653 account queries inside the timer and
657 in the broader grouped sample. All four additional calls were
account checks.

Idle sampling and timed query grouping used ERP-role deltas from
`pg_stat_statements` on the private database. Detailed grouping
brackets the total counter sample and can include a few extra calls.
`reconciliation_sql.py` takes headerless CSV on stdin with calls,
affected rows and normalized SQL per statement delta. Only aggregate
[results](reconciliation.json) are stored. The timing arrays give median,
nearest-rank p95 and maximum in milliseconds. RSS is sampled every 40 ms.
The first optimized run shared the machine with some regression tests.
This local comparison measures the identified SQL burst and does not
establish a general latency improvement.

## Regression checks

230 distinct ERP tests passed including the isolated PostgreSQL runs.
With the runtime role, an up-to-date order finished sync while its
row was locked. Independent changes to kg, note, layers, extra and
missing product rows and a missing map link were repaired. The private
calculation, revision and edit history survived a stale shared template.
Stale forms and locked orders stayed denied. Both releases returned the
same search, list, worker and full admin views on the final fixture
after excluding volatile top-level revisions, epochs and cursors.
The final queue was pending and the opening WIP was waiting.
