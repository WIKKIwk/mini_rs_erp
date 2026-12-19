# Queue progress histories under WebSocket load

The ERP comparison uses release builds at `123fdedc` (252 migrations)
and `4ce091a0` (253 migrations). Accord Mobile V2 stayed at `f5af440e`.
The reference numbers come from the earlier December 19 benchmark.
Columns A and B represent separate runs, in chronological order.
Each latency in the first two rows is the median of ten actions.

| Metric | 1 old | 1 new | 1,000 A old | 1,000 A new | 1,000 B old | 1,000 B new |
|---|---:|---:|---:|---:|---:|---:|
| Start → admin frame, ms | 569.9 | 457.2 | 607.4 | 510.2 | 618.5 | 499.8 |
| Cancel Start → admin frame, ms | 547.5 | 429.8 | 579.4 | 481.8 | 593.5 | 477.2 |
| All deliveries p95, ms | 571.7 | 465.5 | 666.4 | 547.8 | 663.1 | 535.6 |
| Slowest delivery, ms | 583.2 | 476.4 | 689.1 | 593.1 | 695.4 | 555.2 |
| Wide batch reads | 40 | 0 | 40 | 0 | 40 | 0 |
| Batch rows returned | 294,840 | 0 | 294,840 | 0 | 294,840 | 0 |
| Batch query time, ms | 2,301.49 | 0.00 | 2,362.72 | 0.00 | 2,390.62 | 0.00 |
| Journal checks | — | 40 | — | 40 | — | 40 |
| Journal SQL time, ms | — | 1.04 | — | 1.44 | — | 1.06 |
| ERP SQL calls | 4,323 | 2,593 | 44,311 | 42,576 | 42,641 | 42,577 |
| ERP SQL execution, ms | 3,604.0 | 1,347.1 | 4,012.1 | 1,657.6 | 4,009.7 | 1,624.7 |
| ERP CPU, one core % | 89.9 | 92.6 | 96.3 | 100.2 | 95.9 | 101.2 |
| ERP CPU time, s | 10.19 | 8.40 | 12.84 | 10.90 | 12.73 | 10.91 |
| ERP peak RSS, MiB | 441.4 | 158.9 | 933.2 | 615.6 | 1,006.3 | 705.3 |
| Delta JSON bytes | 37,580 | 37,580 | 37,620,000 | 37,586,000 | 37,620,000 | 37,620,000 |
| Deliveries checked | 20 | 20 | 20,000 | 20,000 | 20,000 | 20,000 |
## Interpretation

At 1,000 sockets the median Start frame arrived 16.0% and 19.2% sooner.
Cancel Start improved by 16.9% and 19.6%. In the repeat run the median
interval from observing a committed Start via PostgreSQL NOTIFY to
receiving the decoded V2 message fell from 574.1 to 454.9 ms.
The measurement includes server processing, delivery and client decoding.
The runtime still issued 40,162 account checks during each 1,000-socket run.
Average CPU utilization increased while CPU seconds per 20 events decreased.

[Candidate measurements](progress_batch_queue_2026-12-19.json) include
per-action timing distributions. Arrays give median, p95 and maximum.
The field `frame` is elapsed time to the test frame in milliseconds,
`apply` is the model update duration, and `render` includes the test pump
after applying that change. The `baseline` key denotes one socket on the
candidate build, `thousand` denotes run A, and `verify1000` denotes run B.

## Workload and checks

- A separate PostgreSQL 18.4 instance on loopback used the same local backup
  with 520 maps, 382 queue states and 7,414 progress batches. Only the clone
  received test credentials, migrations and mutations. The ERP release ran
  in a private directory with a 16-connection pool.
- The same operator started a job with an opening WIP QR and cancelled
  that start. Both steps used V2 API methods. A nine-order search kept the
  target visible in the admin sequence window in both states. One warm-up
  pair preceded ten measured pairs, with a barrier after each transition.
- One V2 admin client applied each page change and pumped a
  `ProductionSequenceRow` in a headless Flutter widget test. At 1,000 sockets,
  three additional Flutter processes each ran 333 authenticated V2 streams
  and reducers. All used the same admin account and page. The benchmark
  covers fan-out to 1,000 sockets with one writer. Physical device rendering,
  network latency over the internet and distinct account scopes are outside
  this measurement.
- Frame times start at the V2 method call. Delivery times end after applying
  the model change. The p95 uses the nearest rank across Start and Cancel Start
  deliveries. Receivers checked the target order, alternating state and revision.
  Each group checked its final state against a new HTTP page. The clone
  finished with the order pending and the opening roll waiting.
- The new and old HTTP responses agreed for admin list, search, full snapshot,
  scoped control, worker list and worker detail after excluding connection
  metadata and pagination tokens.
- This Start input changes opening WIP. After warm-up no progress batch
  history changed during the timed actions. A separate check updated a
  batch description in the clone. Its order had 578 rows. One history
  query returned 578 rows. Restoring the description returned another 578.
  A rolled-back update caused no reload. Single-order and reduced peer
  requests retain their direct SQL path.
- ERP SQL measurements use pg_stat_statements deltas for the runtime role,
  including background activity. Batch reads count the wide grouped
  `mini_progress_batches` query. Journal checks are separate. SQL execution
  times sum concurrent calls and do not equal user latency.
- CPU time measures user and system time for the ERP process. The reference
  CPU seconds are derived from its recorded average and wall time. CPU
  utilization uses 100% per core. Peak resident memory was sampled about
  every 40 ms in a shared process across runs. JSON sizes come from re-encoding
  status messages and exclude handshakes, compression and transport headers.
