# WIP batch index at 1,000 queue subscriptions

Two stock release waves at ERP `18929a02` followed by two indexed waves at
`f71b6e8c`. Same private PostgreSQL restore, V2 `237ee1d1`, one worker
driving Start and Cancel Start, one admin widget and 999 V2 listeners
in three groups on the same Mac. Each wave dropped the first pair and
checked all 20 subsequent revisions across all clients. The two waves
per build yield 40,000 deliveries each. Percentiles pool individual
deliveries, which share server work within a revision.

| Worker request to V2 apply, ms | Stock | Indexed |
|---|---:|---:|
| Median | 88.308 | 75.257 |
| p95 | 123.822 | 111.101 |
| Start p95 | 129.035 | 114.854 |
| Cancel Start p95 | 100.395 | 88.292 |
| Cancel Start maximum | 126.069 | 142.568 |

Both waves improved the median and p95. One slower Cancel Start raised
that action's maximum. Each wave recorded 50 map membership queries and
zero map payload misses. This measures only those two SQL query families.

## Where the time changed

A fifth wave enabled the snapshot detail timers. The comparison uses the
[earlier detail wave](snapshot.json) (third record), with the same timer
boundaries. It is separate from the uninstrumented client numbers above.
The first two rows overlap and the remaining rows are nested intervals.

| Mean elapsed ms per revision | Prior trace | Indexed trace |
|---|---:|---:|
| Commit to shared window | 39.594 | 25.926 |
| Scoped snapshot build | 38.037 | 24.267 |
| Station loop | 17.554 | 6.872 |
| Waiting re-entry lookup | 8.443 | 0.063 |
| Previous WIP and contained kadr | 2.299 | 0.017 |
| Batch history equality | 3.397 | 0.004 |

All 20 measured windows had 14 stations, 260 orders, 259 stage hits,
one stage miss, 267 reductions and 103 changed control results, as in
the earlier trace. There were 295 indexed inputs per revision and zero
rows scanned by the fallback. No measured action rebuilt a nonempty
index. These timings describe warm reuse. A changed map or batch history
rebuilds the affected order's index from its ordered rows. The tests
cover invalidation and fallback. Cold and batch-edit latency remain
unmeasured here.

## Reproduction

Follow the [snapshot protocol](snapshot.md) on disposable exports only.
For the fifth wave export `f71b6e8c`, set Q to the absolute path of
this benchmark directory, then run the following from the export root.
The substitutions adjust context lines for the new snapshot input.
The companion patch replaces both probes in the two excluded files.

```sh
git apply --exclude='*/service_stage_snapshot.rs' "$Q/snapshot.patch"
sed -e 's/let Some(work) = self.stage_work_by_order/let Some(snapshot) = self.stage_work_by_order/' \
    -e '/^         let stage_projection = queue_control_stage_projection(/,+2{ s/             projection,/             input,/; s/             batches,/             previous_stage.as_deref(),/; }' \
    "$Q/snapshot_detail.patch" | git apply --exclude='*/service_stage_snapshot.rs' --exclude='*/support_parts/control_projection.rs' -
git apply "$Q/wip_index.patch"
```

Build the disposable profile binary as in the snapshot protocol. Run
`snapshot.py` on the five waves in execution order and verify delivery
counts and p95 against V2 `client_metrics.py`. To reproduce the pooled
figures, subtract the worker request start from every UI and fan apply
timestamp for actions 2 through 21 in each pair of release waves. Use
the median and nearest-rank p95 in milliseconds. The [aggregates](wip_index.json)
contain these pooled values and the five per-wave summaries.
