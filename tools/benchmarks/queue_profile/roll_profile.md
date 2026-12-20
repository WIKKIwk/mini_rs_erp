# Why the fifth resume reached 466 ms

The [earlier runs](roll_flow.md) measured 466.185 and 459.177 ms for the
last lamination subscriber on write 33. With socket timestamps (wave2),
it took 462.780 ms. The main delay was in the grouped Flutter receivers.
One admin widget applied the same revision in 56.081 ms. Worker HTTP
returned in 58.660 ms. Neither is a sequential step in the table.

## Critical path for one socket

Each row ends where the next begins. The start is the V2 worker API call.
The server and clients shared one Mac clock. The last lamination recipient
was in group 1. The application message was 760 bytes before compression.

| Interval | ms | Cumulative ms |
|---|---:|---:|
| Worker call through PostgreSQL commit | 29.614 | 29.614 |
| Wake, build window and encode | 24.087 | 53.701 |
| Dispatch, session checks, authorization and start_send | 7.245 | 60.946 |
| End of start_send through Dart text callback | 400.211 | 461.157 |
| JSON decoding | 0.028 | 461.185 |
| Decoded map through V2 stream event | 1.546 | 462.731 |
| Apply to the page model | 0.049 | 462.780 |

The first window finished flushing on all sockets by 60.961 ms, the
second by 94.146 ms. Both windows were applied everywhere by 625.157 ms.
The first window's median was 177.669 ms and p95 was 430.806 ms.
The commit interval includes request handling. Flush can overlap receipt.
These measurements end at model application, before screen painting.

## Where the receiver time went

The 400.211 ms includes transport, buffering, decompression and Dart
scheduling. During **375.964 ms (93.94%)** of it, other subscriptions on
the same isolate had decoded a map and were waiting for or processing
delivery to the V2 stream listener. This is a clipped union of intervals,
excluding the last socket and counting overlaps once. Intervals longer
than 1 ms alone covered 358.497 ms. The group's 2 ms timer had a 399.354 ms
gap. These are overlapping observations of a queue forming on the client.
They cannot measure pure CPU time or separate the remaining 24.247 ms.

Across the two windows each of 999 grouped listeners had exactly one
decoded-map to listener interval above 1 ms on write 33. Group medians
for these intervals were 1.518, 1.499 and 1.509 ms. Hundreds of short
delays postponed later socket callbacks. The grouped clients share one
admin identity and three Flutter test isolates. This run does not establish
a 466 ms delay on a release build or on 1,000 independent phones.

## Controls and instrumentation effects

All seven complete waves used 1,000 subscriptions, 41 serial writes and
two windows. Each matched 36,000 deltas and 46,000 checkpoints to the
correct socket, revision, window and final page. The original action,
batch, ownership and queue state checks ran throughout. A four-subscriber
smoke test and an unsupported tester launch that issued no writes were
excluded. [Aggregates](roll_profile.json) are in milliseconds unless marked.

| Wave | Probe | Write 33 max ms | Burst of slow stream deliveries |
|---|---|---:|---|
| 2 | Socket and client timestamps | 462.780 | 33 |
| 3 | Extra stages, compression off in group 2, root zone in group 3 | 99.714 | 10–11 in all three groups |
| 4 | Native sampling of group 1 | 502.401 | 33 |
| 5 | 111, 333 and 555 clients per group | 450.072 | None, 33 and 19–20 respectively |
| 7 | VM CPU samples | 485.266 | 33 |
| 8 | VM and iterator current getter timings | 103.278 | 14–15 |
| 9 | VM and next stream pull timings | 103.766 | 10 |

In wave5 the three maxima on write 33 were 78.071, 450.072 and 141.841 ms.
Changing the number of clients per isolate moved the burst even with the
same writes and server. The burst also moved with extra instrumentation.
Those lower write 33 values are probe effects, not performance improvements.

Wave7 collected 225 CPU samples from the three fan isolates between worker
call and local completion of both windows. 38 showed DRT_TypeCheck and
37 of those included TypeTestingStubGenerator. Stack trace capture also
occurred on ordinary writes. The clock offset estimates differed by up to
458 microseconds. Sparse samples cannot assign wall time to VM functions.

In wave8 the current getter took at most 0.141 ms during slow deliveries
on the two burst writes. Wave9 narrowed the delay to the loop in
MobileApiPrivateLive.connectPrivateLive's listen function. From the return
of controller.add through the return of events.moveNext(), before awaiting
its future, the three medians were 2.844, 2.842 and 2.843 ms. This span
accounted for 95.56% of summed slow delivery intervals on write 10. It
includes the pause guard, loop and timing overhead. The extra probes changed
the burst location and duration. This localizes a repeatable bottleneck
without assigning that percentage or a specific VM cause to the original
write 33.

## Reproduction on disposable copies only

Use the [private fixture and six test entries](roll_flow.md) with fresh
clones each time. ERP base 033a2d47 used fanout.patch then roll_trace.patch
from ff823092 in an exported tree. Build release there. V2 base f9b95600
used the following patches from tool/benchmarks/queue_profile in order,
with patch -p1 from the disposable app after copying the test probe.

* All waves start with roll_trace.patch. Wave3 adds only roll_stages.patch.
* Wave5 adds roll_split.patch and passes '[111,333,555]' to roll_flow.py.
  The other waves pass 333.
* Waves 7–9 add roll_split.patch and roll_cpu.patch with --enable-vmservice
  only in the local Flutter test command. Wave8 adds roll_read.patch.
  Wave9 adds roll_read.patch then roll_next.patch.

Save only the current run's qp and qps lines from ERP stderr as markers
after socket shutdown. Keep the private wave directories local. Run
python3 -B check_roll_profile.py and python3 -B roll_tail.py followed by
the wave directories in this directory. roll_profile.py accepts the same
paths for all 41 writes. The tail report lists spikes for writes with at
least ten intervals above 1 ms per isolate across both windows. Close all
temporary processes and remove the private exports, traces and credentials.
