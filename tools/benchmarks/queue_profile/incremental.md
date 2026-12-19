# Incremental queue snapshot computation

The baseline used the [Route cache release](routes.md) from `d1407b9c`.
The candidate includes `9267ca4f` and `e1e2fd5b`. V2 stayed at `f5af440e`.

## Reuse boundary

* The route index keeps each order's valid stations once, in traversal
  order. Sequence version checks use exact station identities. Template,
  visibility and print assignment rules still run on the current map.
* The ERP service reuses an order's stage work when the complete map,
  ordered sessions, progress batches, opening WIP and raw queue state
  for that order across all stations match. Batch histories are shared
  by reference. A changed input, including removal, forces a fresh
  calculation. The reference projection bypasses both caches.
* The stage cache holds up to 1,024 orders in insertion order. An empty
  ID, over 64 nodes, over 128 edges or over 2,048 history rows for an
  order uses the ordinary computation. A history row is a session,
  batch, opening intake or opening batch. These are count limits.
* Output scope, competing orders, capacity, preflight holds, freezes,
  stage controls and action permissions are evaluated each time. This is
  incremental computation inside a snapshot. SQL map reads, revision
  publication and the mobile protocol are unchanged.

## 1,000 connected V2 clients

One temporary PostgreSQL instance used a restored backup with 520 maps
through migration 253. The release ERP used a 16-connection pool. One
worker alternated Start by opening WIP QR and Cancel Start. All streams
observed the same nine-order search in a 246-order admin queue. The
main Flutter widget client rendered the row. Three other Flutter test
processes ran 333 authenticated streams and reducers each.

Each run excluded one warm-up pair, then measured ten pairs with a
barrier between actions. A and B used one candidate process. Each
notification latency starts at receipt by an independent PostgreSQL
listener and ends at main client decode. Method timings start with the
V2 action call. Action rows are medians. Application p95 and maximum
cover 20,000 deliveries in each run. [Aggregate measurements](incremental.json)
give median, nearest-rank p95 and maximum in milliseconds for each
timing array. SQL execution time includes concurrent runtime queries.
Traffic is re-encoded delta JSON. RSS includes retained allocator memory.

| Metric | Route cache | Incremental A | Incremental B |
|---|---:|---:|---:|
| Start notification to decode, ms | 132.8 | 106.7 | 124.0 |
| Cancel Start notification to decode, ms | 127.1 | 114.5 | 126.3 |
| Start method to frame, ms | 176.9 | 157.0 | 165.2 |
| Cancel Start method to frame, ms | 145.5 | 135.1 | 142.2 |
| Start HTTP, ms | 162.8 | 171.9 | 158.1 |
| Cancel Start HTTP, ms | 11.8 | 13.1 | 9.1 |
| All applied p95, ms | 219.4 | 218.3 | 207.5 |
| Latest application, ms | 249.1 | 244.5 | 240.5 |
| ERP CPU time, s | 4.68 | 4.56 | 4.57 |
| ERP CPU, one core % | 108.8 | 106.4 | 111.1 |
| ERP peak RSS, MiB | 618.4 | 626.8 | 720.6 |
| ERP SQL calls | 42,101 | 42,102 | 42,100 |
| ERP SQL execution, ms | 1,115.7 | 1,111.2 | 1,088.8 |
| Account checks | 40,160 | 40,160 | 40,160 |
| Batch journal reads | 20 | 20 | 20 |
| Map JSON rows returned | 25,810 | 25,810 | 25,810 |
| Delta JSON bytes | 37,570,000 | 37,568,000 | 37,580,000 |
| Revision steps per action | 1 | 1 | 1 |
| Verified deliveries | 20,000 | 20,000 | 20,000 |

## Interpretation

Compared with the fresh control, Start medians fell 19.7% and 6.6%.
Cancel Start fell 9.9% and 0.6%. Delivery p95 fell 0.5% and 5.4%.
ERP CPU seconds fell 2.6% and 2.3%. HTTP medians went up in A and
down in B. SQL volume and traffic were effectively unchanged.

The previous [Route cache runs](routes.json) saw 132.7 and 107.4 ms
for Start, 134.9 and 115.5 ms for Cancel Start and 234.8 and 215.2 ms
for delivery p95. The ranges overlap. These short, single-writer
loopback runs cannot establish a consistent latency gain across
distinct users, pages or devices.

Peak RSS rose 1.4% and 16.5% over the fresh control. B started the
timed interval at 720.3 MiB. The previous Route cache runs also rose
from 621.7 to 712.0 MiB. This test does not isolate the incremental
cache's footprint from other memory held across client reconnects.

## Correctness

* The station index passed 108 focused Rust tests. The final code
  passed 125. Each stage also passed 13 isolated PostgreSQL checks
  including the three tests skipped by the regular command.
* Differential tests cover batch and opening WIP transitions, changed
  session reports, repeated stations, edits under one ID, state removal,
  cache eviction and a competing order outside the selected page.
* All 60,000 timed deliveries matched the expected state and revision.
  Each action advanced one revision. Each run ended with the order
  pending and the opening WIP waiting.
* On the same final database state, the warm candidate and baseline
  returned identical admin list, search, worker (35 maps, 288 controls)
  and full (520 maps, 2,127 controls) JSON after excluding top-level
  epoch, version, revision and cursor metadata. The temporary services
  were stopped after verification.
