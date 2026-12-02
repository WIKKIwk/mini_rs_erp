# ERP order, audit and relocation reads

Compared the ERP at `4a09ba67` with the four changes through `6c3e8222`. PostgreSQL 18.4 ran on a private Samsung SSD clone with 520 maps and 7,414 progress batches. The cluster default for `work_mem` was 4 MB.

## Order and audit pages

The production Axum router ran in process in Cargo's debug test profile. The read pool allowed 24 connections. Each round invalidated the service revision and started 1, 5 or 10 simultaneous requests with one synthetic admin session. Page limits ranged from 20 to 29, so concurrent requests could ask for different sets of orders. Each case ran five rounds per version. Timing includes consuming and parsing the HTTP body on the Mac.

| Simultaneous order requests | Median before → after | p95 before → after | Peak ERP RSS before → after | Largest PostgreSQL child RSS before → after |
| --- | --- | --- | --- | --- |
| 1 | 1,497 → 1,158 ms | 1,708 → 1,174 ms | 167 → 169 MiB | 39 → 49 MiB |
| 5 | 3,272 → 1,476 ms | 3,357 → 1,513 ms | 545 → 555 MiB | 46 → 58 MiB |
| 10 | 4,608 → 2,171 ms | 5,233 → 2,953 ms | 1,044 → 1,083 MiB | 49 → 59 MiB |

Peak RSS was sampled with macOS `ps`. PostgreSQL process RSS includes shared pages. The memory figures describe this run.

| Audit page | Median before → after |
| --- | --- |
| First page after invalidation | 7,266 → 7,276 ms |
| Second page at the same revision | 7,262 → 0.30 ms |

All 80 order responses and 10 audit responses matched between versions after removing the run-specific epoch, revision, version and cursor. The audit test used the cursor from the first response to request the second page.

To repeat the router workload on a populated private clone named `erp_opt_clone`, set `ERP_ORDER_BENCH_URL` to its connection URL and run `cargo test --locked --lib order_and_audit_pages_on_clone -- --ignored --nocapture`. The harness uses a read-only database pool. Comparing different builds requires the same harness and database contents in both runs.

## Database reads

| Operation | Median before → after | What was compared |
| --- | --- | --- |
| WIP query, 7,414 rows | 370.11 → 50.35 ms | Eight paired executions of the prepared query, including binary serialization on the server |
| Catalogue fetch | 6.84 → 4.34 ms | Twenty paired reads over libpq, with identical ordered payloads for 264 order maps |
| Relocation response, 1 asset | 0.94 → 0.97 ms | Eight paired reads of committed inventory state |
| Relocation response, 5 assets | 5.67 → 4.12 ms | Same ordered rows and fields |
| Relocation response, 20 assets | 21.80 → 11.39 ms | Same ordered rows and fields across raw material, finished goods and Qolip |

The relocation timings cover the read after commit. The PostgreSQL relocation regression also exercised the write, ordered response, replay, placement versions and warehouse restrictions. The WIP connection returned to 4 MB after commit and rollback, and retained a preconfigured 32 MB budget. Separate regressions covered audit searches, invalidation, stale cursors and committed changes reaching a second reader.
