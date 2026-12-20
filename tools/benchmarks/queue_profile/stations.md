# Incremental apparatus queue controls at 1,000 subscriptions

Two local waves per release reduced the mean per-wave V2 application p95
from 166.31 to 130.01 ms (21.8%). The [earlier profiling study](e2e.md)
used a historical 156.21 ms reference. The new comparison uses the control
rerun on the same isolated PostgreSQL clone as the candidate.

| Measure per wave | Before 1 | Before 2 | After 1 | After 2 |
|---|---:|---:|---:|---:|
| V2 application p50, ms | 126.210 | 129.278 | 92.118 | 91.344 |
| V2 application p95, ms | 162.810 | 169.811 | 130.742 | 129.284 |
| Start p95, ms | 167.564 | 174.500 | 136.057 | 135.404 |
| Cancel Start p95, ms | 145.217 | 161.028 | 104.171 | 103.145 |
| Start notify to admin decode p50, ms | 85.583 | 92.779 | 56.231 | 51.768 |
| Cancel notify to admin decode p50, ms | 89.769 | 95.422 | 55.806 | 56.431 |
| ERP CPU seconds | 2.576 | 2.656 | 1.905 | 1.924 |
| Peak RSS, MiB | 481.92 | 547.77 | 485.38 | 563.27 |
| Active heap, MiB | 502.01 | 500.79 | 509.59 | 508.33 |
| Heap after disconnect, MiB | 130.07 | 128.87 | 137.64 | 136.39 |
| ERP SQL calls | 2,814 | 2,786 | 2,799 | 2,854 |
| SQL execution, ms | 199.75 | 206.79 | 223.23 | 222.44 |
| ERP outbound bytes | 3,520,345 | 3,461,341 | 3,449,361 | 3,513,360 |

CPU time fell 26.8%. The cache cost about 7.6 MiB of additional live
heap. The measured SQL time increased 9.6% and calls increased 0.95%.
Account checks varied between waves. Map payload reads stayed at 100 rows
per wave. Mean Start and Cancel notification-to-decode medians dropped by
35.18 and 36.48 ms. The benchmark measures the whole delivery path and
does not isolate the new station loop duration.

## What gets reused

[The control plan](../../../src/core/production_map/queue/service_parts/control_plan.rs)
checks the current station configuration, live print hold, Qolip policy,
store capabilities and the actual order gates. Every read resolves queue
priority, competitors, re-entry and capacity. Completed peers can return
ahead of orders on the selected page. Only changed control rows go through
the expensive reducer. Transferred material checks that require fresh
stock records bypass reuse. Invalid input identities, cold reads and
eviction also cause fresh computation.

The stage work allocation identifies the map, sessions, progress batches,
opening WIP and all station states for that order. The key additionally
checks material assignments, stage and order controls. The cache retains
at most 128 stations and 4,096 rows per cache, with one candidate per
station. A different view can replace that candidate. A reader never
returns another view's rows just because the station matches. Generation
changes within one epoch can share input-validated entries. Page results
and authoritative writes still follow the existing revision checks.

## Method and checks

ERP baseline `c492e439` used the same release binary as the earlier study
(SHA-256 `7fab0ce239ad6ea48d2fc420f8aa7a1cf02c8a67f64921a45e63e2c13bbb58e6`).
Candidate `05570540` used release SHA-256
`52702023f39bfe4585f8f76ddfc553c3db5a4c2ce405f06001b1853af772a6ee`.
V2 `2cd2c555` ran the same uninstrumented client workload for both releases.
The two waves for each build shared its process. Compilation and test
activity overlapped parts of the experiment. Treat these figures as local
measurements. The four waves used one disposable loopback cluster with
520 maps, migration 255 and a 16-connection pool.

The V2 worker alternated opening WIP Start and Cancel Start. A headless
admin and three groups of 333 V2 clients shared a nine-order window on a
246-order queue. Each wave discarded one pair and measured ten pairs.
All four waves passed the five Flutter tests and verified 20,000 model
updates each, one revision per action, correct alternating states and
fresh-read agreement at the end. The fixture returned to pending with
WIP waiting, and all client connections closed. [Aggregate data](stations.json)
use median, nearest-rank p95 and maximum for timing arrays. The two
independent calculations of all-client p95 and maximum agreed exactly.
Median rounding differed by up to one microsecond.

The new four-row regression test counted 4, 4, 4, 4, 4 reducer calls
on the original code. With caching it observed 4, 0, 2, 3, 3 and matched
a fresh reference calculation after every change. A second test warmed
the cache before a downtime and checked that Start remained denied after
a failed write. The production map test selection passed 615 tests with
three ignored. Two migration tests initially failed to create a legacy
index. The disposable cluster's template was configured to grant the
table owner execution of test admin functions in newly created databases.
The whole selection then passed. No application migration was changed.

The separate repository file-length check still fails on pre-existing
oversized sources. All edited production files passed its 500-line limit.
