"""Compare old and new lib-test binaries on the same private migrated database."""
import argparse
import math
import os
import statistics
import subprocess

from collections import defaultdict


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--before", required=True)
    parser.add_argument("--after", required=True)
    parser.add_argument("--psql", default="psql")
    parser.add_argument("--blocks", type=int, default=1)
    args = parser.parse_args()
    def sql(statement):
        return subprocess.check_output([args.psql, os.environ["ERP_ORDER_BENCH_URL"],
                                        "-XAtq", "-v", "ON_ERROR_STOP=1", "-c", statement], text=True).strip()
    assert sql("SELECT current_database()") == "erp_opt_clone"
    expected = {}
    samples = defaultdict(list)
    if args.blocks < 1:
        parser.error("--blocks must be positive")
    sequence = [("before", args.before), ("after", args.after), ("after", args.after), ("before", args.before)]
    for label, binary in sequence * args.blocks:
        sql("SELECT pg_stat_statements_reset()")
        result = subprocess.check_output([binary, "parallel_queue_pages_on_clone", "--ignored", "--nocapture"], text=True)
        count = 0
        for line in result.splitlines():
            if not line.startswith("QUEUE "):
                continue
            _, _round, group, user, status, micros, digest = line.split()
            assert status == "200"
            assert expected.setdefault((group,user), digest) == digest
            samples[label, group].append(int(micros)/1000)
            count += 1
        assert count == 33
        calls = sql("""SELECT coalesce(sum(calls),0) FROM pg_stat_statements
                       WHERE query LIKE 'SELECT map_json FROM mini_production_maps%'
                       AND query LIKE '%map_json->>%LIKE%'""")
        checks = sql("""SELECT coalesce(sum(calls),0) FROM pg_stat_statements
                        WHERE query LIKE 'SELECT epoch::text, SUM(ticks)::bigint FROM mini_order_page_revision%'""")
        print(label, "catalogue SQL calls / 33 openings:", calls,
              "revision reads:", checks, flush=True)
    for key, values in samples.items():
        print(*key, "n",len(values), "p50 ms",round(statistics.median(values),1),
              "p95 ms",round(sorted(values)[math.ceil(len(values)*.95)-1],1))


if __name__ == "__main__":
    main()
