# Queue commit notifications under 1,000 V2 subscriptions

The [earlier profile](README.md) isolated a second invalidation after a local
queue write. This comparison uses regular releases without timing probes.
The PostgreSQL listener and triggers stayed enabled in all three runs.

* Control was the unchanged release from the earlier profile, ERP source at
  `cfc4dc75`. Both candidate runs used `a9e3e792`. V2 stayed at `f5af440e`.
  A separate PostgreSQL instance restored the same 520-map backup and applied
  migrations through 253. The test used a 16-connection ERP pool on loopback.
* One worker alternated Start with an opening WIP QR and Cancel Start. One
  headless Flutter admin rendered a nine-row search result from a 246-order
  queue. Three other Flutter processes each ran 333 V2 streams and reducers.
  All subscribers shared the same account and page. This measures local
  fan-out with one writer. It excludes internet latency and device GPU time.
* Each run discarded a warm-up pair and then measured 10 pairs. All clients
  checked state, order and revision. Final pages agreed with fresh HTTP reads.
  Each run ended with the order pending and opening WIP waiting. A separate
  listener timestamped each notification and verified the target state.
  The first interval starts at this observation, a proxy for commit visibility,
  and ends at the main admin's decoded event.
* Individual actions use medians. Combined delivery p95 covers 20,000
  transitions from method invocation through client model application. CPU
  and PostgreSQL totals cover the same 20 actions. SQL execution sums include
  concurrent and background work. Traffic counts re-encoded delta JSON bytes.
  Peak RSS was sampled every 40 ms. The second candidate run reused its ERP
  process. See [measurements](dedup.json) for median, nearest-rank p95 and
  maximum in each timing array. All timing arrays use milliseconds.

| Metric | Control | Candidate A | Candidate B |
|---|---:|---:|---:|
| Start notification to decode, ms | 430.8 | 251.5 | 219.3 |
| Cancel Start notification to decode, ms | 436.4 | 254.7 | 220.5 |
| Start method to frame, ms | 475.8 | 298.5 | 262.0 |
| Cancel Start method to frame, ms | 453.2 | 275.1 | 234.1 |
| Start HTTP, ms | 497.1 | 287.7 | 279.9 |
| Cancel Start HTTP, ms | 11.4 | 15.7 | 9.3 |
| All applied p95, ms | 530.3 | 337.1 | 327.1 |
| Latest application, ms | 586.0 | 364.4 | 355.0 |
| ERP CPU time, s | 10.70 | 6.89 | 6.77 |
| ERP CPU, one core % | 100.9 | 102.4 | 103.2 |
| ERP peak RSS, MiB | 616.7 | 592.0 | 699.0 |
| ERP SQL calls | 42,575 | 43,799 | 42,127 |
| ERP SQL execution, ms | 1,595.9 | 1,136.8 | 1,059.6 |
| Account checks | 40,162 | 40,160 | 40,160 |
| Batch journal reads | 40 | 20 | 20 |
| Map JSON rows returned | 46,410 | 25,810 | 25,810 |
| Delta JSON bytes | 37,578,000 | 37,568,000 | 37,580,000 |
| Revision steps per action | 2 | 1 | 1 |
| Verified deliveries | 20,000 | 20,000 | 20,000 |

The Start interval previously measured at 454.9 ms was 430.8 ms in the
fresh control. Relative to this control, the two candidate medians were
41.6% and 49.1% lower. Delivery p95 fell 36.4% and 38.3%. CPU seconds
fell 35.6% and 36.7% while CPU utilization stayed near one core. SQL
execution time fell 28.8% and 33.6%. SQL call count, peak RSS and Cancel
Start HTTP time varied in both directions. Traffic was effectively unchanged.

## Correctness

The queue progress and Cancel Start transactions set a fresh local
`queue:` tag through the existing production trigger setting. The writer
publishes only after successful commit and before follow-up reads. Each
reader uses its own bounded registry. A matching tag can be claimed by
either the writer or LISTEN. An evicted tag can cause an extra invalidation.
Different committed tags, generic writes, invalid payloads and listener
reconnects still invalidate. The revision guard remains in place.

Both candidate runs had one queue notification per action and the client
revision advanced by one. The control advanced by two. All three runs
confirmed the requested state on every receiver, then checked the final
order against a new HTTP read. No production database or live deployment
was used. The profiling patch also applies to the original and new sources.

Focused tests passed for the listener, two readers, rollback, neighbouring
sequence and print operations, role changes, queue controls, failed writes,
WIP and Cancel Start. The 37 library checks used in-memory HTTP fixtures
with explicit isolated URLs for PostgreSQL tests. The 16 Cancel Start checks
used the private PostgreSQL socket so the runtime-role test could switch
users without reusing the administrator's TCP password.
