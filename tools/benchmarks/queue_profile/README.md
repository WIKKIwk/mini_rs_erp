# Rust queue delivery profile, 2026-12-19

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
