"""Group ERP pg_stat_statements deltas without exporting query text or parameters."""

import collections
import csv
import json
import sys

# Transaction commands and advisory locks can also belong to a worker action.
# Keep them separate and attribute them only in an idle control.
GROUPS = {
    "snapshot_locks": "SELECT calculation_json FROM mini_orders WHERE id = $1 FOR UPDATE",
    "order_upserts": "INSERT INTO mini_orders (id, code, order_number",
    "product_deletes": "DELETE FROM mini_order_products WHERE order_id = $1 AND NOT",
    "product_upserts": "INSERT INTO mini_order_products (id, order_id, item_code",
    "map_links": "UPDATE mini_production_maps SET order_id = $1",
    "templates": "SELECT payload_json FROM mini_quick_order_templates ORDER BY",
    "checks": "WITH sync_targets AS",
    "advisory": "SELECT pg_advisory_xact_lock(hashtextextended(",
    "accounts": "SELECT requested.ref, a.principal_ref IS NOT NULL AS present",
}


def summarize(rows):
    calls = collections.Counter()
    writes = 0
    for count, affected, sql in rows:
        query = " ".join(sql.split())
        name = next((key for key, prefix in GROUPS.items() if query.startswith(prefix)), None)
        if name is None:
            name = query.lower() if query in ("BEGIN", "COMMIT") else "other"
        calls[name] += int(count)
        if name in ("order_upserts", "product_deletes", "product_upserts", "map_links"):
            writes += int(affected)
    return {"calls": dict(calls), "total": sum(calls.values()), "write_rows": writes}


if __name__ == "__main__":
    # CSV via stdin, one interval of deltas, no header: calls, rows, query.
    print(json.dumps(summarize(csv.reader(sys.stdin)), indent=2))
