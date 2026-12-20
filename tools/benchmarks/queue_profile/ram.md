# Queue reconnect memory on macOS arm64

ERP `a89e6f5d` ([account checks](account-checks.md)) and `5fb6717f`
(including `62fb9941`) used V2 `f5af440e`, migration 254, a private
loopback PostgreSQL cluster and a release ERP with a 16-connection pool.
The original release was reused. All measurements below are local.

## What remained after disconnect

The same process served each build's reconnect rounds. After all client
connections closed, the live heap returned to about 125 MiB on both builds.
On the second baseline disconnect, `vmmap` reported 520.5 MiB resident in
empty malloc small regions alone. macOS can retain reusable pages in RSS.
Live allocated bytes, RSS and physical footprint measure different things.
The gap is consistent with allocator retention. This short test cannot
rule out slow leaks in a longer run.

With 1,000 clients the control released 1,000 blocks of 384 KiB each,
2,000 of 48 KiB, 1,000 of 64 KiB and 1,000 of 16 KiB on disconnect.
A window-only control on the original binary with
`MINI_ERP_WS_WINDOW_BITS=12` changed the 384 KiB class to 272 KiB.
The patch uses 13 bits by default for `page_delta_v1` to keep more
history for successive deltas. This reduced the class to 288 KiB.
Other routes still default to 15 bits. Explicit settings, compression
negotiation, per-client dictionary ownership and client window limits
remain in effect.

The input decoder now waits for compressed data and the page reader
allocates its large future only on a feed cache miss. The two large
48 KiB allocations per socket disappear from the net size histogram.
The histogram measures class counts without identifying call stacks.

## Repeated V2 deliveries

The first control connection wave ended after the warm-up pair when a
blank `nettop` counter interrupted the recorder. Its timings are excluded.
The first candidate wave completed all 20 actions. The comparison uses
the second and third waves of each process. One V2 widget and three
groups of 333 V2 streams shared a single admin and a nine-order search
in a 246-order queue. A separate V2 worker performed QR Start and
Cancel Start on opening WIP. Each measured wave discarded one warm-up
pair and applied ten more pairs with barriers. Heap and VM captures
were outside the timed actions. Timing arrays in [ram.json](ram.json)
are median, nearest-rank p95 and maximum in milliseconds.

| Metric | Original 2 | Original 3 | Optimized 2 | Optimized 3 |
|---|---:|---:|---:|---:|
| Active live heap, MiB | 676.05 | 676.26 | 496.73 | 496.76 |
| Closed live heap, MiB | 124.44 | 124.64 | 124.79 | 124.82 |
| Closed RSS, MiB | 738.36 | 753.72 | 543.75 | 564.62 |
| Closed malloc fragmentation, MiB | 479.0 | 478.9 | 341.3 | 357.9 |
| Approximate outbound TCP bytes | 3,232,000 | 3,146,353 | 3,511,342 | 3,495,349 |
| Start notification to decode, ms | 77.9 | 87.3 | 78.9 | 87.3 |
| Cancel Start notification to decode, ms | 76.4 | 93.1 | 81.3 | 89.3 |
| Start method to frame, ms | 117.0 | 122.0 | 117.1 | 124.1 |
| Cancel Start method to frame, ms | 95.3 | 107.5 | 95.7 | 102.4 |
| Start HTTP, ms | 134.3 | 130.8 | 130.3 | 131.1 |
| Cancel Start HTTP, ms | 10.0 | 10.1 | 11.0 | 9.4 |
| All applied p95, ms | 158.4 | 156.2 | 161.0 | 153.6 |
| Latest application, ms | 184.8 | 183.4 | 189.2 | 178.4 |
| ERP CPU time, s | 2.56 | 2.57 | 2.57 | 2.60 |
| ERP CPU, one core % | 79.9 | 80.9 | 80.1 | 82.6 |
| ERP peak RSS, MiB | 733.5 | 753.4 | 542.9 | 564.3 |
| ERP SQL calls | 2,662 | 2,703 | 2,672 | 4,366 |
| ERP SQL execution, ms | 479.1 | 476.4 | 494.2 | 488.9 |
| Account checks | 632 | 675 | 641 | 670 |
| Batch journal reads | 20 | 20 | 20 | 20 |
| Map JSON rows returned | 100 | 100 | 100 | 100 |
| Delta JSON bytes | 37,574,000 | 37,580,000 | 37,580,000 | 37,580,000 |
| Revision steps per action | 1 | 1 | 1 | 1 |
| Verified deliveries | 20,000 | 20,000 | 20,000 | 20,000 |

Socket counters from `nettop` are an estimate of outgoing bytes on
the private ERP port, including HTTP. Blank per-socket samples count
as zero. Polling and socket turnover affect the delta. JSON sizes are
measured after decoding. In these two rounds the mean estimate rose 9.9% with the shorter history.
Mean peak RSS fell 25.5%. Application p95 moved in both directions.
The third optimized wave recorded 4,366 SQL calls versus 2,703 in the
control. The role-wide count includes concurrent work. The recorded
query groups do not explain the excess. SQL execution was 489 versus
476 ms, with the same 100 map rows and 20 journal reads. The cause
of the higher call count remains unverified.

## Three more reconnect waves

After the V2 runs each process served three additional Dart WebSocket
waves. Each opened 1,000 authenticated page streams in groups of 25,
checked all ready frames against the HTTP version and closed every
connection. Capture started one second after client close.

| Wave | Open RSS, MiB | Closed RSS, MiB | Closed live, MiB | Closed TCP |
|---|---:|---:|---:|---:|
| Original 1 | 815.89 | 817.80 | 124.62 | 0 |
| Original 2 | 831.95 | 832.33 | 124.62 | 0 |
| Original 3 | 834.25 | 834.31 | 124.62 | 0 |
| Optimized 1 | 612.12 | 614.67 | 124.82 | 0 |
| Optimized 2 | 623.78 | 624.05 | 124.82 | 0 |
| Optimized 3 | 627.05 | 627.05 | 124.82 | 0 |

## Verification

* 125 transport tests and 218 distinct ERP tests passed, including
  the private PostgreSQL snapshot, reconnect, account and route checks.
* All 60,000 timed candidate deliveries matched the expected revision
  and state. The first optimized wave peaked at 473.77 MiB. The
  earlier account-check benchmark measured 624.75 and 726.55 MiB.
* Two admin sessions shared 1,000 Dart sockets. After logout, 500
  received no Start and the other 500 received it. Blocking the account
  closed the remainder without delivering Cancel Start. The worker
  remained active. Final queue state was pending and opening WIP waiting.
* The first HTTP comparison crossed the security test's extra action pair
  and differed on one completion timestamp. With both releases reading
  the same post-test state the nine-order search, 246-order list,
  worker queue (35 maps and 288 controls) and full view (520 maps and
  2,127 controls) matched after dropping top-level revision, epoch and
  cursor metadata. Completion timestamps were included in the comparison.

For each capture prefix, save `heap -s --noContent --showSizes PID`
to `PREFIX.heap` and `vmmap -summary PID` to `PREFIX.vm` on macOS.
Use `python3 reconnect_memory.py ACTIVE_PREFIX CLOSED_PREFIX` to compare
those snapshots. Capture RSS independently before sampling and check
established connections on the private port. Only aggregates are stored.
