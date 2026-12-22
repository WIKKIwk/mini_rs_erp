# Production report files

Deploy ERP before V2. The existing raw GET stays available for earlier clients.
V2 uses the following routes under `/v1/mobile/admin/production-maps/production-report`.
Each request requires an authenticated admin or brigader with the corresponding
capability. Only the requesting account and role can poll or download a job.

| Method | Path | Response |
| --- | --- | --- |
| POST | `/matches` | Matching `order_ids` for the work map |
| POST | `/exports` | Job ID and status, including files if ready within 300 ms |
| GET | `/exports/{id}` | Status after waiting up to two seconds |
| GET | `/exports/{id}/files/{index}` | Private attachment with its original content type |

Example export request

```json
{
  "from": "2026-10-01",
  "to": "2026-10-31",
  "order_ids": [],
  "conditions": [
    {"family": "pechat", "statuses": ["completed"]},
    {"machines": ["apparatus:default:asset-010"], "statuses": ["pending"]}
  ],
  "format": "Excel"
}
```

Dates are inclusive Tashkent calendar days, up to 366 days. Omit `format` for
`/matches`. A record must satisfy every condition at the order level. Each
condition can restrict family, machines, statuses and workers. Empty order IDs
select all matching orders. The server resolves apparatus names, workers and
author from the production snapshot and authenticated session.

`preparing` returns HTTP 202. Poll until HTTP 200 with `ready` or `failed`.
A ready job contains an array of files with index, name, size in bytes and
optional worker. Empty results have no files. Each workbook, CSV bundle or
PDF covers the same 18 sections. One selected worker gets one personal file.
Other requests get a combined file and, when workers are present, a ZIP of
personal files. CSV bundles contain one CSV per section.

## Resource limits

Each ERP process runs one export at a time and reserves a separate read slot
for matches and earlier clients. Up to four exports can be active or queued,
one per owner. A duplicate can join an active job or reuse a result for 30
seconds with the same production revision. HTTP 429 indicates a busy queue.
The database transaction is read-only with a 25 second statement timeout.
Rendering runs on a blocking worker after the database connection is released.
It checks a three minute deadline, a 150,000 record budget including links,
products and stages, and 5,000 pages per PDF. Snapshot and combined output
limits are each 64 MiB. Oversized exports fail without serving partial files.

Downloads expire after ten minutes or earlier under cache pressure (96 MiB,
64 jobs). A restart clears the in-memory cache. Use process affinity for
multiple replicas. A missing or expired job returns HTTP 404. Resubmit the
original request to generate a fresh download.

Run `cargo test -p mini_rs_reports --locked` for table parity, filtering and
format checks. Run `cargo run --release -p mini_rs_reports --example export_load`
for synthetic file generation timings excluding database and network time.
