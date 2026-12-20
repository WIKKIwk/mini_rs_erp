# Commit to ready sequence window at 1,000 subscriptions

The [previous paired profile](fanout.md) measured 40.13 and 39.76 ms
p95 from PostgreSQL commit to the shared window. Here the same interval
was **40.61 and 39.75 ms p95**, with a combined mean of **39.13 ms**.
The scoped snapshot builder accounted for 37.57 ms on average. The
balance includes invalidation, entering the page read, publishing the
new snapshot, projecting rows and finishing the window. WebSocket
authorization, fan-out and Dart processing happen after this interval.

## Where the time went

Mean elapsed milliseconds over the 40 measured actions in the two
primary traces. These seven groups partition the interval. Each branch
of a parallel read contributes only through the enclosing join.

| Work | Mean ms | Share |
|---|---:|---:|
| Station loop across 14 apparatuses | 16.986 | 43.4% |
| Output maps, stage and queue states, visibility, programs, sort and cleanup | 4.711 | 12.0% |
| Queue reads, control setup, configuration and parallel joins | 4.636 | 11.8% |
| Stage work and its indexes | 4.627 | 11.8% |
| Two indexed map reads, including materialization | 3.780 | 9.7% |
| Scope discovery, projections and sequence versions | 2.830 | 7.2% |
| Invalidation, page setup, publication and final page | 1.566 | 4.0% |

Start averaged 39.15 ms and Cancel Start averaged 39.12 ms. The timer
around station controls includes 7.99 ms for constructing inputs and
recomputing pending controls, 4.21 ms checking completed orders for
possible re-entry, 2.68 ms building and comparing the control plan,
and 2.10 ms for the rest, including ordering and saving controls.
These are subdivisions of the first row.

## Cache behavior

A nine-row search result still used 260 scoped orders and 14 apparatuses.
The first map query examined 511 candidates. The second returned 519 maps
for the expanded scope including competitors. The two passes produced
1,030 map index entries per action, with all payloads and route topologies
reused. Across both measured waves the map cache issued zero payload
miss queries. The index fetches took 1.76 ms combined on the Rust side
and copying cached maps took 1.54 ms. The remaining 0.48 ms covered
connections, transactions, version checks, ordering and collection.

PostgreSQL recorded 50 matching index statements and 25,710 returned
rows per wave for the ERP database role. This includes work outside the
20 profiled windows. The per-window counts above come only from the
task processing the shared page. The server's SQL execution counters
and caller elapsed times overlap.

Stage work reused 259 of 260 entries and recomputed one. All 260
compiled programs were reused. The station loop examined 2,127 queue
memberships including 146 completed entries. Of 2,114 control rows,
1,847 were reused and 267 were recomputed. Eight station caches were
written. Counts refer to order and apparatus pairs, so one order can
affect multiple rows. These counts held for every measured primary action.

## Why one action changed the control plan

A separate detail run measured 39.59 ms mean commit-to-window time.
It compared each cache key with its previous candidate and each rebuilt
control with the former value. For every Start and Cancel Start, 258 of
the 267 cache misses came only from apparatus activity or capacity gates.
Nine had another change, including eight with a different stage work
allocation. Candidate inputs overlap. For example, the active order and
the capacity test each changed for 259 rows. The
[control plan](../../../src/core/production_map/queue/service_parts/control_plan.rs)
checks both on every read.

Of 267 recomputed controls, 164 were equal and 103 differed. The
allowed action list changed on 99 and the blocking reason on 102.
These sets overlap. Reusing every peer's old control on a single-order
change would have produced stale results.

The detailed timers isolate three batch operations. Durations below
are sums of calls per window averaged over the detail run. They are
already inside the outer timings, so do not add them to the table above.

| Operation | Mean ms | Where it happens |
|---|---:|---|
| [Find waiting re-entry stage](../../../src/core/production_map/queue/support.rs#L64) | 8.443 | Scan progress batches and resolve waiting routes for completed peers and pending controls |
| [Compare stage cache batch histories](../../../src/core/production_map/service_stage_snapshot.rs#L76) | 3.397 | Validate a stage cache candidate against its batches |
| [Compute stage inputs](../../../src/core/production_map/queue/support_parts/control_projection.rs#L99) | 2.299 | Resolve previous WIP availability and input frame count |

These operations account for approximately 14.14 ms of the 39.59 ms
detail run. The re-entry timer spans both the completed-peer pass and
the pending-control pass. It measures the whole helper, including route
lookups. This explains why it exceeds the completed-peer pass alone.
The 3.397 ms comparison is in-memory work despite the stage cache's high
hit rate. There is no measured speedup here.

## Controls

The same V2 worker alternated QR opening WIP Start and Cancel Start.
A headless admin and three groups of 333 V2 subscribers used the same
account and nine-order window on the 246-order queue. A private
PostgreSQL restore contained 520 maps and 255 migrations. Each release
used the same order, worker and WIP batch. One warm-up pair and ten
measured pairs ran in each wave.

| Run | Commit to window p95, ms | Worker call to V2 application p95, ms |
|---|---:|---:|
| Primary 1 | 40.605 | 124.368 |
| Primary 2 | 39.747 | 122.282 |
| Detailed | 40.318 | 126.349 |
| Stock ERP | Uninstrumented | 130.581 |

All 20 Flutter test executions passed. The V2 and ERP analyzers agreed
on p95 and maximum across 80,000 measured applications. Each traced
action had one invalidation and one shared window rebuild for the same
revision. Checks included alternating queue states, consecutive revisions,
agreement with fresh HTTP reads, a final pending order and waiting WIP.
These local measurements include runtime scheduling and probe overhead.
No shipping code was changed and the temporary services were stopped.

## Measurement and reproduction

Use disposable exports, an isolated loopback database, private credentials
and the existing V2 queue benchmark protocol. The fixture writes Start and
Cancel Start. Do not use production services. The benchmark never needs a
live database dump.

1. Export ERP `6000a2d8` as in the [profiling guide](README.md), including
   Cargo.toml, Cargo.lock, src, crates, third_party and migrations. Apply
   [snapshot.patch](snapshot.patch) alone for the primary trace. For the
   detail run apply [snapshot_detail.patch](snapshot_detail.patch) on top.
   Build `snapshot_profile_erp` with the same offline, locked release flags.
   The first patch supplies the binary entry. Use a stock release as control.
2. In a disposable V2 export at `237ee1d1` apply the queue profile
   `socket.patch` and `client.patch` in that order. Follow the client-only
   README instructions with `QUEUE_PROFILE_BYTES=skip`, a common local
   clock, 22 actions and groups of 333. Capture only stderr lines starting
   with `qp ` in the private `markers` file for that wave. Stock ERP has
   an empty file. The snapshot trace is buffered in task-local memory and
   emitted once per window after the final timestamp.
3. Save a `map_sql` JSON object per wave with `index` and `miss` arrays of
   calls, server execution ms and rows. Subtract pg_stat_statements totals
   before the first measured action from those after the last one. Filter
   by test database and ERP role. Match the scope membership query using
   canonical_alternative_apparatus_id and the versioned map_json miss query.
4. From this directory run `python3 -B check_snapshot.py` and
   `python3 -B snapshot.py <wave> ...`. Keep raw data private.

[Aggregate data](snapshot.json) follows execution order. The client
`applied` arrays are median, nearest-rank p95 and maximum in milliseconds.
Trace timings are mean, median, nearest-rank p95 and maximum in milliseconds.
Count arrays contain minimum, mean and maximum. Each `steps` key names
the ending timestamp of a consecutive interval in `snapshot.py`'s PATH.
The `nested` figures overlap these steps. For concurrent branches they
measure time from the join starting until that branch completed, including
scheduler delays. The detail timers are accumulated per window.
