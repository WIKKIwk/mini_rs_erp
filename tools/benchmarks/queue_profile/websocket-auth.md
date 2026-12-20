# WebSocket delivery and authorization at 1,000 subscriptions

The clearest savings were ERP CPU time and account queries. Across all
eight waves, the release with both changes used 5.67% less CPU time and
32.86% fewer account SQL calls per wave. End-to-end p95 varied enough
that these results do not establish a reliable latency improvement.

## Matched runs after compilation

Mean per-wave p95 fell from 129.83 to 127.26 ms. The [previous apparatus
benchmark](stations.md) measured 130.01 ms. Active heap stayed near
509 MiB and peak RSS rose 1.90%. SQL execution time was almost unchanged
despite fewer calls. Changes use the means of the two waves per release.

| Measure per wave | Before 1 | Before 2 | After 1 | After 2 | Change |
|---|---:|---:|---:|---:|---:|
| V2 application p50, ms | 93.339 | 90.653 | 93.513 | 88.879 | -0.87% |
| V2 application p95, ms | 130.522 | 129.147 | 130.559 | 123.955 | -1.99% |
| Start p95, ms | 137.663 | 130.054 | 135.654 | 128.717 | -1.25% |
| Cancel Start p95, ms | 108.064 | 123.300 | 106.545 | 99.609 | -10.90% |
| Commit to V2 application p95, ms | 94.815 | 101.502 | 94.360 | 92.921 | -4.60% |
| Start notify to admin decode p50, ms | 53.852 | 51.677 | 43.326 | 43.594 | -17.63% |
| Cancel notify to admin decode p50, ms | 56.820 | 60.611 | 43.996 | 43.473 | -25.51% |
| ERP CPU seconds | 1.888 | 1.882 | 1.751 | 1.750 | -7.14% |
| Peak RSS, MiB | 501.140 | 545.020 | 507.520 | 558.470 | +1.90% |
| Active heap, MiB | 509.640 | 508.430 | 509.610 | 508.410 | 0.00% |
| Heap after disconnect, MiB | 137.700 | 136.530 | 137.660 | 136.500 | -0.03% |
| ERP SQL calls | 2,828 | 2,781 | 2,580 | 2,588 | -7.86% |
| Account SQL calls | 685 | 639 | 435 | 448 | -33.31% |
| Account SQL execution, ms | 13.812 | 13.445 | 10.309 | 10.608 | -23.26% |
| All ERP SQL execution, ms | 227.384 | 210.194 | 227.488 | 208.931 | -0.26% |
| ERP outbound bytes | 3,454,352 | 3,508,352 | 3,446,368 | 3,513,361 | -0.04% |

## Variation and measurement

The [aggregate results](websocket-auth.json) include both sets. In the
first set, Rust test compilation overlapped the first candidate wave.
The four p95 values were 127.405, 120.189, 143.080 and 123.421 ms in
control then candidate order. We repeated both releases after compilation
and tests finished. Across both sets the mean per-wave p95 increased from
126.82 to 130.25 ms (+2.71%) and SQL execution time rose 7.08%. Machine
load and run order limit these estimates. The two changes were measured
together.

ERP releases from `a2411399` and `16052939` used the same disposable
loopback PostgreSQL cluster with 520 maps and 255 migrations. Each set
ran two waves per binary, control first. A V2 worker from `2cd2c555` used a QR code
to start opening WIP and then issued Cancel Start. A headless admin and three groups
of 333 V2 subscribers shared a nine-order window from a 246-order queue.
These were 1,000 page subscriptions to the same account. The raw TCP
count includes other client connections.

The first pair warmed the system. The next ten pairs produced 20,000
checked applications per wave. [Trace validation](e2e.py) and a separate
calculation agreed on each p95. Timing arrays contain the median,
nearest-rank p95 and maximum in milliseconds. Application latency starts
at the worker API call and ends when V2 applies the update to its model.
Commit-to-application starts at the PostgreSQL transaction commit.
Notification-to-decode tracks a single admin. CPU time, SQL counters,
sampled RSS and outbound bytes cover the measured actions. Active heap
was sampled before disconnect.

All eight waves passed five Flutter tests each, with 160,000 measured
updates, a single revision per action, correct alternating states and
fresh-read agreement. Each wave read 100 map payloads and returned to
pending with WIP waiting. All measured connections closed.

## Access checks

The role store resolves the current binding and definition under one
shared read lock. Only built-in definitions are static. Session validity,
active account checks and live permissions still apply per socket.
The prepared UTF-8 delta can share its allocation across sends. Each
socket retains its own compression and timeout.

The targeted Rust suite passed 92 tests plus two database-only tests on
isolated databases. Cases included invalid role files, legacy assignments,
missing definitions, permission changes, scope isolation and buffer reuse.

Two additional checks used a V2 worker and Dart WebSocket clients on
two sessions of the same account, 500 subscriptions each.

- After logout, all 500 sockets of that session closed without page data.
  The other 500 received Start. Blocking the account closed those 500
  without the Cancel Start update. Both old sessions stayed invalid after
  unblocking and the worker retained access.
- With both new sessions still authenticated, removing page permissions
  via the role assignment API yielded only a forbidden response followed
  by closure on all 1,000 sockets.

The temporary ERP and PostgreSQL instances were stopped after the checks.
