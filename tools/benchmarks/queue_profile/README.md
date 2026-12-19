# Rust queue delivery profile, 2026-12-19

One local write produced two invalidations. Across both profiled runs
with normal notifications, 40 actions caused 80 snapshot builds. The
server discarded 40 builds and published 40 revisions. Routing the
second signal away in a private diagnostic run reduced median Start
latency by 42–43% relative to those runs. No production fix is included.

## Reproducing the interval

The [previous run](../progress_batch_queue_2026-12-19.md) measured 454.862 ms
for Start in the second 1,000-socket run. The clock starts when a separate
PostgreSQL listener observes a notification and verifies the target queue
state using another connection. The timestamp is taken **before** verification.
It approximates commit visibility. It ends at the main V2 admin's decoded
WebSocket event, before model application or rendering.

| Release run | Start median, ms | Cancel Start median, ms | ERP CPU seconds | ERP SQL execution, ms |
|---|---:|---:|---:|---:|
| With short stack sample | 458.611 | 460.667 | 10.72 | 1,676 |
| Without profiler | 442.163 | 440.425 | 10.82 | 1,627 |

Both runs used the unmodified ERP release (source at `aeba4f19`, binary
SHA-256 `d4d8c1869b1226ca38ddf447ff62f71cbb474757c153a80ec736eca91f169cf0`)
and V2 `f5af440e`. A private cluster restored from the same backup was
migrated to 253, with separate credentials and a 16-connection ERP pool.
One operator alternated opening WIP QR Start and Cancel Start. One headless
Flutter admin and three groups of 333 V2 subscribers shared one admin account
and a nine-order search on a 246-order queue. Each run excluded a warm-up
pair, then verified ten pairs, 20,000 state transitions across receivers,
matching revisions, and final parity with HTTP. The clone finished pending
with WIP waiting. These are local loopback results with one writer.

## Stack evidence

macOS `sample` attached only to the temporary ERP for four seconds at
2 ms intervals during the first run. The call graph contains 1,074 inclusive
samples of the snapshot builder, 601 of `snapshot_order_action_control`,
426 of `is_final_work_stage_node`, 521 of `linear_work_stages`, 381 of
`reachable_node_ids`, 376 of `route_successors`, and 361 of
`stage_node_ids_match_for_map`. These are nested frame counts across
threads. They overlap, include possible waits, and cannot be converted
directly into milliseconds. This points to route traversal as a candidate for direct timing.

## Running the probes on a disposable copy

The [timing patch](timings.patch) is for this source revision and a private
benchmark only. Apply to a clean export. No normal ERP target loads it.

```sh
set -eu
umask 077
scratch=$(mktemp -d)
git archive aeba4f19 Cargo.toml Cargo.lock src crates third_party migrations | tar -x -C "$scratch"
patch_file="$PWD/tools/benchmarks/queue_profile/timings.patch"
(cd "$scratch" && git apply --check "$patch_file" && git apply "$patch_file")
printf '\n[[bin]]\nname = "queue_profile_erp"\npath = "src/main.rs"\n' >> "$scratch/Cargo.toml"
accord-ssd erp cargo build --release --locked --offline --manifest-path "$scratch/Cargo.toml" \
    --target-dir "$PWD/target" --bin queue_profile_erp
```

Run the resulting binary only in the isolated test environment, with stderr
directed to a private file. Lines beginning with `qp` contain Unix
microseconds, a stage name and numerical fields. They contain no order,
apparatus or account identifiers. Use a single writer, a common local clock
and a barrier between actions. Sort on timestamp. Partition by client request
start and check the final revision against V2 before calculating durations.

* `invalidate`, `miss`, `discard`, `accept`, `window_ready` and `diff` record
  the relevant revision. The first two map reads report candidate and peer
  row counts. SQLx fetch includes transfer and decoding JSON values.
* Each `sent` timestamp follows one socket send. Its fields are revision,
  lock request, lock acquired, current window returned and frame prepared,
  all but revision in Unix microseconds. A send returning does not establish
  delivery to a device. Match the revision to the client observations.
* Subtract each pair of `sum_*` counter readings enclosing a station loop.
  The fields are process-wide call count and inclusive elapsed nanoseconds
  measured with Rust `Instant`. Other tasks executing these functions in
  the same interval may contribute. Child costs overlap parents. The probes
  include synchronous logging and timers, so compare against the plain run.

The `discard` probe marks the point immediately **before** the revision
test. A build is rejected only when a later miss supersedes it without
an intervening `accept`. The accepted build passes the same test.

## Why the snapshot is built twice

[Start](../../../src/core/production_map/queue/execution_parts/completion_progress_build_snapshot.rs#L194)
and [Cancel Start](../../../src/core/production_map/cancel_start.rs#L97)
call `notify_live()` after the write. This increments the snapshot revision.
PostgreSQL also emits a generic `state` message for this transaction. The
[listener](../../../src/db/postgres_production_map/realtime.rs#L182)
collects messages for 10 ms and then
[invalidates the cache](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L263)
again. The generic message carries no commit identity to deduplicate.
The second invalidation arrived 10.2–26.9 ms after the first in run A,
while the first build was still running. The
[revision guard](../../../src/core/production_map/service_worker_snapshot.rs#L192)
correctly rejected that result and rebuilt for the new revision.

For each of the 20 measured actions in A, the trace showed two sequential
builds under the same scope lock, one acceptance, one window, one frame
encoding and 1,000 socket sends matching the V2 revision. The Start HTTP
control reused the accepted snapshot. Taking the median across sockets and then across
actions gave a feed lock wait of 434.5 ms. It overlaps the shared build.

### Timeline of a profiled Start

Arithmetic means over ten Starts in A allow the consecutive sections to add
up. The external listener and ERP clocks can differ by a fraction of a
millisecond in scheduling. The profiled release has extra timer and logging
costs, so these timings explain a reproduction of the original interval.

| Consecutive section | Mean ms |
|---|---:|
| Notification observed to first build | 0.10 |
| First build, rejected | 215.78 |
| Retry gap | 0.92 |
| Second build, accepted | 216.20 |
| Finish page and reach diff | 1.51 |
| Diff and encode | 0.06 |
| Encoded frame to main V2 decode | 42.22 |
| **Total** | **476.79** |

The last interval includes scheduling, fan-out, transport and decoding.
No individual socket was identified as the main admin on the server.
Across all 20 actions the first and last server sends returned a median
2.0 and 81.7 ms after encoding. The last send can finish after the main
admin decodes its event.

### Inside the two builds

| Consecutive work per Start in A | Mean ms |
|---|---:|
| Input queues, two map reads per build, scope expansion | 73.10 |
| Controls, projection and sequence setup | 19.11 |
| Station scope setup | 1.86 |
| Concurrent detail reads | 8.27 |
| Work by stage and indexes | 42.85 |
| Station loop | 274.14 |
| Finish join, statuses, programs, snapshot | 12.64 |

Each build loaded 511 candidates and 519 maps including queue peers, then
selected 260 orders for detailed controls. The nine visible rows are a
later search result. In the station loops, 4,228 calls per Start to
`snapshot_order_action_control` took a mean 234.9 ms inclusive. Of this,
160.1 ms covered the
[rezka final-stage condition](../../../src/core/production_map/queue/service_parts/snapshot_order_action_control.rs#L42).
[Final-stage lookup](../../../src/core/production_map/chain/mod.rs#L253)
enumerates the route and the next-stage lookup
[enumerates it again](../../../src/core/production_map/chain/stages_for_node.rs#L70).
The median Start recorded 2,606 final-stage checks, 5,260 linear route
enumerations and 64,044 successor calls during these loops. These nested
costs are already in the station row.

### Isolated A/B/A check

For B only, the private clone sent the two generic trigger functions'
notifications to a separate channel monitored by the timing client.
ERP still published each local write. The original function definitions
were restored and compared before repeating A. This isolates the extra
signal in a single-writer lab. Redirecting live notifications would break
invalidation for other processes and external writes. A production change
would need to identify the same commit across both publishers and preserve
the revision guard for genuinely new commits.

| Metric | A · normal | B · local only | A · restored |
|---|---:|---:|---:|
| Start notification to decode, ms | 482.6 | 273.4 | 469.0 |
| Cancel Start notification to decode, ms | 477.5 | 273.5 | 466.0 |
| Start method to frame, ms | 525.5 | 314.5 | 510.8 |
| Cancel Start method to frame, ms | 495.1 | 287.3 | 480.2 |
| All deliveries p95, ms | 563.2 | 339.5 | 557.0 |
| Builds / rejected | 40 / 20 | 20 / 0 | 40 / 20 |
| ERP CPU seconds | 11.92 | 7.62 | 11.88 |
| ERP SQL calls | 44,254 | 42,106 | 42,579 |
| ERP SQL execution, ms | 1,677 | 1,075 | 1,636 |

Each latency is a median of ten actions except p95, which covers all
20,000 deliveries per run from method invocation to model application.
ERP CPU and SQL are totals for 20 actions. SQL includes concurrent and
background work, so it cannot be added to wall time. Account checks
remained near 40,000 even with one signal. The reduction in snapshot
work explains the large change in latency. Each run checked final HTTP
agreement, revision and state, including the clone's pending order and
waiting WIP. The 1,000 connections shared the same account and view.

[Per-action data](events.json) lists columns in each run. Times in event
rows are microseconds. The action, call counts and their units are explicit.
`first_invalidation` is signed relative to the external listener observation,
`gap_between_signals` is zero for the one-signal case. `first_send` and
`last_send` start at encoding completion. `frame`, `p95_applied` and
`latest_applied` start at method invocation. `maps` is a subset of
`inputs`. Each SQL group reports calls, cumulative execution milliseconds
and rows from matching query text in pg_stat_statements. Groups are selected
subsets. Process RSS peaks include memory retained between runs.
