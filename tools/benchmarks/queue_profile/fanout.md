# Delivering one page delta to 1,000 WebSockets

The V2 client benchmark previously measured 119.50 ms mean p95 with byte
counting off. Two matched traces on this workload measured 125.281 and
116.980 ms. The average of their p95 values was **121.13 ms**.
Ready delta to last server flush took **9.52 ms** at the same summary
level. The time from a framed message to its Dart string callback was
much more sensitive to the number of subscriptions sharing a process.

## Two balanced traces

Each trace used a separate admin widget and three Flutter processes
with 333 subscriptions each. Percentiles below are computed separately
over 20 actions for first and last flush, 20 events for the single admin,
19,980 for the grouped clients and 20,000 for all per-send measures.

| P95 interval, ms | Trace 1 | Trace 2 |
|---|---:|---:|
| Delta ready to first flush | 0.765 | 0.643 |
| Delta ready to last flush | 9.194 | 9.847 |
| Delta ready to individual flush | 8.036 | 8.146 |
| Authorization per recipient | 4.750 | 5.160 |
| Time inside account checks per recipient | 4.746 | 5.156 |
| Deflate per recipient | 0.035 | 0.036 |
| Flush per recipient | 0.010 | 0.011 |
| Frame to Dart callback, grouped clients | 41.563 | 41.969 |
| Frame to Dart callback, single widget | 1.457 | 0.956 |
| Dart callback to model, grouped clients | 0.181 | 0.188 |

Each send in these traces encountered two active-account checks. The
session check follows session lookup and the route check enforces current
page permissions. Their measured waits include batching, database round
trips and task scheduling. The service shares pending account reads, so
two checks do not imply two SQL statements per send. Both checks remained
enabled. The feed lock includes waiting for the shared window to build.

## Where a single p95 observation spent its time

Each column follows one Start delivery at rank 19,000. Only these
consecutive intervals can be added. A flush can overlap reception, so
the common boundary here is just after framing and before flush.

| Non-overlapping interval, ms | Trace 1 | Trace 2 |
|---|---:|---:|
| Worker API call to PostgreSQL commit | 36.500 | 29.719 |
| Commit to shared window built | 38.670 | 38.247 |
| Window to prepared UTF-8 delta | 0.083 | 0.078 |
| Prepared delta to recipient ready | 3.477 | 2.407 |
| Session lookup and active check | 4.321 | 2.481 |
| Route authorization | 1.190 | 5.874 |
| Sink readiness, compression and framing | 0.014 | 0.033 |
| Framed to Dart string callback | 40.928 | 38.007 |
| Callback to applied model | 0.098 | 0.134 |
| **Total** | **125.281** | **116.980** |

The 400 observations nearest p95 in each trace were all Start. Mean
commit-to-window times for those deliveries were 39.18 and 38.62 ms.
Frame-to-callback times averaged 37.90 and 39.26 ms. This interval
includes the local transport, decompression and Dart scheduling. These
measurements cannot isolate pure network latency or predict performance
on 1,000 independent phones.

## Varying client concurrency

Two additional traces used the same 1,000 subscriptions and swapped the
111 and 555 groups between processes. Columns are per-group p95 values.
The server flush and frame-to-callback intervals overlap.

| Subscriptions per process | Prepared to flush, ms | Frame to Dart, ms | End to end, ms |
|---:|---:|---:|---:|
| 111 | 7.795 / 7.780 | 14.892 / 14.498 | 90.453 / 89.846 |
| 333 | 7.803 / 7.825 | 40.760 / 40.881 | 115.450 / 114.891 |
| 555 | 7.803 / 7.788 | 65.562 / 65.765 | 138.437 / 137.995 |

The difference followed the number of subscriptions sharing a Flutter
process. The server flushed each group on a similar schedule. The single
admin in these two waves saw frame-to-callback p95 of 1.023 and 1.146 ms.

## Controls and checks

The [aggregate results](fanout.json) list the initial stock control,
two balanced traces, two unequal traces and a final stock control.
Both controls used the same client probe without server timing markers.
The first control overlapped Rust compilation and measured 133.035 ms
p95. The final control measured 123.080 ms. All measurements are local.
Differences between short runs include machine load and tracing overhead.

The fixture used an isolated PostgreSQL restore with 520 maps, 255
migrations, a 16-connection pool and a nine-order search. The same worker,
opening WIP batch and order ID were reused across restarts even when
queue position changed. All subscribers shared one admin account. Each
wave excluded a warm-up pair then measured ten QR Start and Cancel Start
pairs. The client-side and paired calculations matched across 120,000
measured applications. The four paired traces matched 80,000 measured
server sends to client updates. Each action advanced one revision.
All 30 Flutter test executions passed. Fresh reads agreed with the final
page, queue state returned to pending and WIP returned to waiting.
The test services were stopped. No shipping sources were changed.

## Reproducing the measurements

Run on isolated data and temporary source copies only. Keep both
benchmark patches out of application builds. Use the release build procedure from [the queue probe](README.md),
substituting `5e6ec8e4` for `aeba4f19`, `fanout.patch` for `timings.patch`
and `fan_profile_erp` for `queue_profile_erp`. Skip the step that appends
a binary as this patch already adds it to Cargo.toml. Run the matching
V2 queue client
probe with `socket.patch`, `client.patch` and `peers.patch` applied in
that order, with byte counting disabled. See the V2 queue profile README
for the private driver protocol.

Capture only the server stderr lines beginning with `qp ` and `qps ` in a
private `markers` file per wave, including both warm-up actions. A stock
server has an empty markers file. Each traced wave must have 22,000
unique revision and connection pairs. Run `python3 check_fanout.py` and
`python3 fanout.py <wave> ...` from this directory. Publish only aggregate
results. Timing arrays in [the data](fanout.json) are median, nearest-rank
p95 and maximum in milliseconds. The connection and revision check
includes the warm-up pair. Reported values exclude it.
