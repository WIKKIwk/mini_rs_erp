# Queue delivery at 1,000 V2 subscriptions

The largest measured server span was the apparatus loop in
[queue_action_controls_for_snapshot_scope](../../../src/core/production_map/queue/service_parts/queue_action_controls_for_apparatus.rs#L347).
Its median was 54.545 and 53.645 ms per update in two deep runs.
This includes sequence reconstruction, effective states, capacity, station
context and the per-order action controls. The probe does not isolate one
of these functions as the sole cause. The inner parallel reads had already
finished, taking 2.266 and 2.350 ms median in the warm window.

| Wave | All p50, ms | All p95, ms | Start p95, ms | Cancel Start p95, ms |
|---|---:|---:|---:|---:|
| Original binaries | 122.903 | 160.007 | 166.571 | 140.446 |
| Per-peer tracing | 125.182 | 165.002 | 172.532 | 139.371 |
| Deep 1 | 130.045 | 169.586 | 179.621 | 143.164 |
| Deep 2 | 127.471 | 163.479 | 167.222 | 143.605 |

The uninstrumented p95 was 3.80 ms above the previous mean. The control
shared some machine time with compilation. Both deep runs used the same
server process. These numbers measure variability and profiling overhead
together. No performance change was deployed.

## Two individual paths at the combined p95

In each of the three traced waves all 400 observations around the p95
were Start. The two deep runs give these exact paths in milliseconds.

| Sequential interval | Deep 1 | Deep 2 |
|---|---:|---:|
| V2 method to ERP handler | 1.009 | 0.946 |
| Handler to acquired write transaction | 20.291 | 18.405 |
| Transaction marker to PostgreSQL commit record | 21.567 | 17.556 |
| Commit through shared window and delta preparation, excluding apparatus loop | 22.802 | 21.628 |
| Apparatus loop inside that shared build | 55.299 | 52.345 |
| Shared delta to peer ready | 2.680 | 3.343 |
| Peer frame preparation and authorization | 20.961 | 24.213 |
| Sink readiness and framing including compression | 0.012 | 0.014 |
| Framed to Dart WebSocket string callback | 24.847 | 24.928 |
| JSON decode, dispatch and V2 model application | 0.118 | 0.101 |
| **Whole path** | **169.586** | **163.479** |

The transaction marker follows pool acquisition and BEGIN, before tagging
the queue notification. It includes server logic and SQL until the commit
record. For the shared build, the final delta diff and serialization took
only 0.080 and 0.098 ms on these paths. Waiting for the feed mutex includes
the shared build, so counting that wait again would inflate the total.

The interval after framing includes socket flush, loopback, inflation and
Dart event scheduling. Its median was 0.228 and 0.253 ms for the single
widget process versus 16.012 and 16.334 ms for grouped clients. Across each
group of 333, the median sum of per-client apply intervals was 17.898 and
18.440 ms per update. The additional benchmark byte counting after applying
each model contributed 6.093 and 5.971 ms of summed spans per group.
Earlier callbacks can delay later clients. These sums are diagnostic only.

## Checks

Four waves passed five Flutter tests each. Every wave checked a warm-up pair
and 20 measured actions, 1,000 subscriptions, 20,000 measured applications,
one committed queue notification per action and contiguous revisions.
The worker received cancel controls. All clients observed the expected
alternating states, with no resync. Final order IDs, state and version were
compared to fresh reads on the widget and one member of each group. The
remaining members were checked for action count and matching final version.
The disposable fixture ended pending with WIP waiting. A second calculation
from the existing benchmark agreed on all four latency distributions.
The trace checker also rejected a duplicate peer, missing send, reversed
client timestamps and a stale revision. These checks cover the exercised
workflow only.

The first tracing patch is ERP `ca35bd91` with V2 `334bbfa9`. The deeper
probes are ERP `e6447e61` with V2 `2cd2c555`. Production sources, database
schema and authorization paths were left unchanged in both checkouts.

## What the clock measures

[The earlier 156.21 ms](history.md) is the mean of three nearest-rank p95s
(163.783, 151.661 and 153.182 ms). Each p95 spans 20,000 deliveries, from
entry into the worker V2 API call through the receiving admin's V2 page
reducer. Start and Cancel Start share this distribution. Neither the
worker's HTTP return nor a Flutter paint is the end of that clock.

The control used the original release while the traced builds used a separate
binary from ERP `0a3d9c53` and a test-only copy of V2 `f5af440e`. All builds used
a private loopback PostgreSQL clone at migration 255 with 520 maps, a
16-connection pool and commit timestamp tracking. A single administrative
identity subscribed to the same nine-order window on a 246-order queue
through one headless widget and three Flutter test processes with 333
subscriptions each. A separate V2 worker ran opening WIP QR Start and
Cancel Start. The first pair warmed the caches. Ten more pairs were timed.
The barrier required all subscribers and the HTTP reply before the next
write. This tests shared delivery on one Mac. It does not measure 1,000
independent phones, Internet latency or device rendering.

All probes read Unix microseconds on this host. PostgreSQL's commit record
timestamp comes from the updated queue row's xmin. A separate LISTEN observer
checked the committed state. Neither signal alone measures SQL execution.
The server adds a numeric peer ID only to the initial ready message. Joining
on revision and peer preserves the identical window key and shared delta
payload. The server buffers one numeric row per delivery and writes in batches
of 1,000. Instrumentation, log writes, machine load and periodic jobs can
shift timings. This is a new measurement of the same path. The original
runs lacked these spans, so their exact breakdown is unavailable.

[Aggregate results](e2e.json) use milliseconds. Arrays contain median,
nearest-rank p95 and maximum. `at_p95` is one complete path at rank 19,000.
`p94_to_p96_mean` averages ranks 18,801–19,200 to reduce sensitivity to a
single client. Only the disjoint spans from the **same** observations add
to the total. Feed lock wait overlaps the shared build. HTTP and LISTEN run
in parallel. Flush and compression are diagnostics within broader intervals.
Completion times inside asynchronous joins include scheduling and other
work on the same task. They cannot be added as independent query costs.

## Replaying the probes

Use a disposable directory outside the checkout. Never apply the patch to
a deployed server or point this write workload at an active database.

```sh
scratch=$(mktemp -d)
git archive 0a3d9c53 Cargo.toml Cargo.lock src crates third_party migrations | tar -x -C "$scratch"
patch_file="$PWD/tools/benchmarks/queue_profile/e2e.patch"
(cd "$scratch" && git apply --check "$patch_file" && git apply "$patch_file")
accord-ssd erp cargo build --release --locked --offline --manifest-path "$scratch/Cargo.toml" \
  --target-dir "$scratch/target" --bin queue_profile_erp
```

Run the disposable server with the clone and follow the V2
`tool/benchmarks/queue_profile/README.md` client protocol. Collect only
`qp ` and `qps ` lines from this wave's stderr into `marks`. Keep each wave in
a fresh directory with the client barrier files and `flutter.log`. Omit
`marks` for an uninstrumented baseline. The private driver writes `results`
with these fields for the offline analyzer.

- `connections` contains established ERP loopback socket counts before and
  after measurement. Distinct subscriber identities are checked separately.
- `kinds` contains one `queue` per action. For each notification, query the
  target row in `mini_queue_states` by canonical apparatus and order ID and
  check that its state alternates between `in_progress` and `pending`.
- `commits` contains the 22 values of
  `(extract(epoch from pg_xact_commit_timestamp(xmin))*1000000)::bigint`.
  `notify` holds pairs of listener and verification times in Unix microseconds.

Analyze before disposing of private raw data. The offline scripts do not
connect to a database. The corruption tests use temporary copies.

```sh
python3 -B tools/benchmarks/queue_profile/check_e2e.py "$wave"
python3 -B tools/benchmarks/queue_profile/e2e.py "$control" "$wave"
```
