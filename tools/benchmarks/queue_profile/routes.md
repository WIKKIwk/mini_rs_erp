# Queue route reuse across snapshots

Regular ERP releases at `d63781f4` and `d1407b9c` used V2 `f5af440e`.
The control binary is the same release used for the two
[notification deduplication measurements](dedup.md).
The PostgreSQL notification and local publisher both remained active.

## What changed

* Queue controls reuse the current projection's physical stages and
  adjacency when checking whether a particular Rezka occurrence is final.
  The lookup excludes Flexo branches reserved for selected or retained rolls.
  The legacy fallback for an empty node ID still uses station identity.
* Each service snapshot cache retains up to 1,024 route definitions in
  insertion order. The order ID locates the candidate. The complete ordered
  node and edge lists must match for reuse. A replacement does not change
  the graph held by existing readers. Maps with an empty ID, more than 64
  nodes or more than 128 edges use the ordinary per-projection cache.
* Only stages and adjacency survive a snapshot change. Fingerprints, WIP
  routing decisions, permissions, sessions and controls still use the
  current inputs. Worker scope selection and queue controls can share
  traversal results. No database migration or V2 API change was required.

## Local comparison with 1,000 V2 subscriptions

One temporary PostgreSQL cluster restored the 520-map backup through
migration 253. The release server used a 16-connection pool. A worker
alternated opening WIP QR Start and Cancel Start. The admin subscribed to
a nine-order search within a 246-order queue. One Flutter widget test
rendered the main admin row. Three Flutter processes each ran another
333 authenticated streams and reducers on the same account and page.

Each run excluded one warm-up pair and measured ten further pairs with a
barrier after each action. A and B used the same candidate process.
The first two rows start at an independent PostgreSQL listener's timestamp
before it verified the committed state. They end at V2 message decode.
Frame timing starts with the V2 method call. Per-action latency is the
median. Combined p95 and maximum run from that call through model
application across 20,000 deliveries. This measures a warm, single-writer
loopback workload. Distinct user scopes, device rendering and internet
latency remain outside the benchmark.

| Metric | Control | Route cache A | Route cache B |
|---|---:|---:|---:|
| Start notification to decode, ms | 226.9 | 132.7 | 107.4 |
| Cancel Start notification to decode, ms | 229.1 | 134.9 | 115.5 |
| Start method to frame, ms | 274.5 | 183.9 | 153.9 |
| Cancel Start method to frame, ms | 242.2 | 149.7 | 128.7 |
| Start HTTP, ms | 277.7 | 173.2 | 166.8 |
| Cancel Start HTTP, ms | 14.8 | 10.2 | 9.6 |
| All applied p95, ms | 327.0 | 234.8 | 215.2 |
| Latest application, ms | 356.7 | 268.2 | 235.5 |
| ERP CPU time, s | 6.71 | 4.67 | 4.66 |
| ERP CPU, one core % | 102.6 | 105.2 | 109.1 |
| ERP peak RSS, MiB | 618.8 | 621.7 | 712.0 |
| ERP SQL calls | 42,126 | 42,105 | 42,100 |
| ERP SQL execution, ms | 1,087.4 | 1,107.8 | 1,078.2 |
| Account checks | 40,160 | 40,160 | 40,160 |
| Batch journal reads | 20 | 20 | 20 |
| Map JSON rows returned | 25,810 | 25,810 | 25,810 |
| Delta JSON bytes | 37,570,000 | 37,568,000 | 37,580,000 |
| Revision steps per action | 1 | 1 | 1 |
| Verified deliveries | 20,000 | 20,000 | 20,000 |

The preceding [deduplication runs](dedup.md) measured Start at 251.5 and
219.3 ms. The fresh control measured 226.9 ms. Relative to that control,
the two candidate medians fell 41.5% and 52.7%. Delivery p95 fell 28.2%
and 34.2%. ERP CPU seconds fell 30.4% and 30.6%, although average CPU
utilization during the shorter runs rose slightly.

SQL time and re-encoded delta bytes changed little. The SQL totals include
concurrent and background queries by the runtime role. Peak process RSS
was 0.5% higher in A and 15.1% higher in B than the control. B started
the timed phase at 711.6 MiB. This comparison does not isolate cache memory
from allocator retention or other server state across repeated connections.
[Aggregate data](routes.json) includes median, nearest-rank p95 and maximum
in milliseconds for each timing array.

## Correctness checks

* 107 focused Rust tests and 13 PostgreSQL checks passed. These include
  reference projection comparisons, repeated Rezka stages, Flexo roll
  branches, edits under the same order ID, cache eviction, parallel readers,
  worker handoffs, stale QR validation and concurrent roll claims.
* Across the three runs all 60,000 measured deliveries had the expected
  state and revision. Each group checked its final page against HTTP.
  Each run ended with the order pending and opening WIP waiting.
* On the same final clone state, the warm candidate and the original
  release returned equal JSON for the admin list, search, worker queue
  (35 maps and 288 controls) and full snapshot (520 maps and 2,127 controls).
  Only top-level epoch, revision, version and cursor metadata were excluded.
  The test cluster and temporary services were removed after verification.
