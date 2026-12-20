# Roll production under 1,000 V2 subscriptions

Two runs against fresh copies of the same isolated database. Stock ERP
`95025952` (release SHA-256 `a00de704abae95f098d56891a4ffe3eb986cd91ee8333752fb252b3685055076`),
V2 probe `f9b95600`, unmodified app networking. One Mac ran PostgreSQL,
ERP, two assigned operators in separate Flutter processes, one admin
widget and 999 other V2 subscribers in three processes. The subscribers
shared one admin identity. Each socket subscribed to two sequence windows
of 11 orders, one for lamination and one for cutting. The actors issued
one write at a time after every client applied both preceding windows.

## Results

Milliseconds from the start of the V2 worker API call through application
of the affected station's window. Per-action quantiles pool deliveries
across both runs. Deliveries from the same write share server work.
The 4-subscriber smoke test was excluded. No measured cycles were dropped.

| Action | Writes | Median | p95 |
|---|---:|---:|---:|
| Temporary pause | 12 | 83.612 | 140.191 |
| Resume temporary pause | 12 | 85.236 | 134.530 |
| Detach roll via operator pause | 12 | 71.171 | 98.434 |
| Cutting start with new QR | 2 | 137.101 | 168.163 |
| Cutting merge with new QR | 10 | 84.478 | 107.670 |
| Resume after detach | 12 | 83.915 | 291.489 |
| Finish lamination session | 12 | 81.478 | 120.363 |
| Lamination start with upstream QR | 10 | 88.842 | 116.672 |

Across 82,000 subscriber observations the median was 83.116 ms and p95
132.998 ms. Waiting for **both** windows gave 115.660 and 173.778 ms.
Each run delivered 36,000 deltas and 46,000 checkpoints. Merge kept the
same queue state and delivered checkpoints for both windows. Temporary
pause advanced the revision by two on five measured transitions per run.
The driver verified a single new action event and the expected states
for each transition. Every subscriber applied both windows in order and
matched fresh page versions, order IDs and target states at the end.

The 22 separate scoped QR lookups took 3.802 ms median and 24.472 ms p95.
These are read-only HTTP timings. They precede the write timer. Roll IDs
and QR values came from real ERP batches. The test uses offline print
preparation and skips physical camera and printer operation.

**Tail latency repeated on write 33**, the fifth resume after detach.
The database committed at 29.962 / 27.302 ms, worker HTTP returned at
61.092 / 54.200 ms, the admin applied lamination at 61.800 / 59.012 ms
and the slowest subscriber applied it at 466.185 / 459.177 ms. Both
windows took up to 632.724 / 674.736 ms. The measurements do not isolate
server fan-out, scheduling and client decoding within that interval.

| ERP resource | Run 1 | Run 2 |
|---|---:|---:|
| PostgreSQL calls | 8,102 | 8,134 |
| SQL execution ms | 730.936 | 735.740 |
| ERP CPU seconds | 5.808 | 5.502 |
| ERP RSS at ready / sampled peak MiB | 517.39 / 558.61 | 510.77 / 549.05 |

Samples span both workers' preparations, QR calls and all 41 writes per
run. SQL totals use pg_stat_statements filtered by database and ERP role.
RSS was sampled at readiness and after each delivery barrier. The two
windows, action mix and cold first writes differ from the earlier
single-window Start / Cancel Start benchmark.

## Business checks

One active lamination session and five waiting inputs yielded six closed
sessions per run. A temporary pause and its resume created no output.
Ordinary operator pause persisted detach_roll, created one measured roll
and moved the session to roll_detached. Cutting scanned and claimed the
new roll, starting once and merging five more rolls into the same session.
Each lamination resume preserved its input and session. Finish created
one additional measured batch and processed the input. The first five
finishes returned the order to pending. The sixth closed the stage and
removed its row. Cutting stayed active. A separate lookup of its claimed
QR returned HTTP 400 progress_batch_in_use with unchanged owner, revision,
status and latest queue event.

## Replay on a disposable fixture

Use private loopback services only. The [driver](roll_flow.py) expects
a private mode-0700 /tmp/accord-flow.* directory in PGHOST, PostgreSQL
on 55492 with its socket there, data directory pg, commit timestamps and
pg_stat_statements enabled, and the ERP executable mini_rs_erp in that
directory on 18932 with erp.pid. Use the authorized offline backup and
test-only credentials as in the queue fixture. The database name is
bench_order_stream_v2. Restore an identical clean seed before each run.

1. In the private root write a JSON file named flow with worker, cutter
   and admin tokens, ref and cutRef worker IDs, app and cut apparatus IDs,
   id for the order, session for its active lamination run, and search
   and searchCut for the matching sequence pages. Confirm the six inputs,
   idle assigned cutter, closed upstream and eligible controls above.
   Never commit this file or raw wave data.
2. Export unpatched V2 to a disposable test directory as for the existing
   queue probe. Copy tool/benchmarks/queue_profile/roll_flow.dart.txt as
   test/queue_profile/probe.dart. Create six Flutter test entries importing
   it and invoking workerMain(0), workerMain(1), adminMain(), fanMain(1),
   fanMain(2) and fanMain(3) respectively. Set QUEUE_PROFILE_DIR to PGHOST.
3. Create a fresh private wave directory directly under PGHOST with a
   name starting with wave. Write its absolute path to PGHOST/current.
   Run roll_flow.py 333 with Python, psycopg 3 and psutil. Once config and
   count exist, run flutter test --no-pub --concurrency=6 --reporter
   expanded test/queue_profile from the export with a file limit of 4096.
   Capture Flutter stdout and stderr as flutter.log inside the wave.
4. After both processes succeed, run roll_metrics.py with the two wave
   directories as arguments. The [aggregate JSON](roll_flow.json) uses
   milliseconds except for explicit unit suffixes. Stop the isolated
   services and remove the private exports and credentials.
