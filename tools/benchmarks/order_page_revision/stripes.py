"""Compare 32/64 stripes at the same offered SQL rate on a disposable clone."""
import argparse
import concurrent.futures
import csv
import math
import os
from pathlib import Path
import subprocess
import tempfile
import time

from two_nodes import Node


def percentile(values, q):
    return round(sorted(values)[math.ceil(len(values) * q) - 1], 2) if values else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pg-bin", type=Path, required=True)
    parser.add_argument("--binary", required=True)
    args = parser.parse_args()
    db = os.environ["ERP_ORDER_BENCH_URL"]
    def sql(query):
        run = subprocess.run([args.pg_bin/"psql", db, "-XAtq", "-v", "ON_ERROR_STOP=1", "-f", "-"],
                             input=query, text=True, capture_output=True, check=True)
        return run.stdout.strip()
    assert sql("SELECT current_database()") == "erp_opt_clone"
    original = sql("SELECT pg_get_functiondef('mini_tick_order_page()'::regprocedure)")
    assert "writer::text::numeric, 32" in original
    with tempfile.TemporaryDirectory(prefix="erp-stripes-") as root:
        root = Path(root)
        writer = root / "writer.sql"
        writer.write_text(r"""\set idx random(0,199)
BEGIN;
UPDATE mini_production_maps SET lifecycle_changed_at=clock_timestamp()
WHERE id=(SELECT id FROM mini_production_maps WHERE id LIKE 'zakaz-%' ORDER BY id OFFSET :idx LIMIT 1);
SELECT pg_sleep(.04);
COMMIT;
""")
        reader = root / "reader.sql"
        reader.write_text("SELECT epoch::text,sum(ticks)::bigint FROM mini_order_page_revision GROUP BY epoch;")
        observations = {n: ([],[],[],[],[]) for n in (32,64)}
        node = Node(args.binary, root, "load-reader", False)
        try:
            for turn, stripes in enumerate((32,64,64,32)):
                extra = """INSERT INTO mini_order_page_revision(bucket,epoch)
                        SELECT n,epoch FROM generate_series(32,63)n CROSS JOIN
                        (SELECT epoch FROM mini_order_page_revision LIMIT 1)s ON CONFLICT DO NOTHING;"""
                collapse = """UPDATE mini_order_page_revision SET ticks=ticks+(SELECT coalesce(sum(ticks),0)::bigint
                        FROM mini_order_page_revision WHERE bucket>=32) WHERE bucket=0;
                        DELETE FROM mini_order_page_revision WHERE bucket>=32;"""
                sql("BEGIN;"+(extra if stripes==64 else collapse)+original.replace(
                    "writer::text::numeric, 32", f"writer::text::numeric, {stripes}")+";COMMIT;")
                prefix = root/f"log{turn}"
                process = subprocess.Popen([args.pg_bin/"pgbench", db, "-n", "-c", "24", "-j", "4",
                    "-R", "400", "-T", "10", "--random-seed=42", "-l", "--log-prefix="+str(prefix),
                    "-f", str(writer)+"@1", "-f", str(reader)+"@3"], stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE, text=True)
                writes, reads, ok, conflicts, waits = observations[stripes]
                write_start, read_start = len(writes), len(reads)
                def http_poll():
                    while process.poll() is None:
                        started = time.monotonic()
                        status,_ = node.page(limit=20)
                        ms = (time.monotonic()-started)*1000
                        assert status in (200,409), status
                        (ok if status==200 else conflicts).append(ms)
                        time.sleep(.07)
                with concurrent.futures.ThreadPoolExecutor(1) as ex:
                    http = ex.submit(http_poll)
                    while process.poll() is None:
                        waits.append(int(sql("SELECT count(*) FROM pg_stat_activity WHERE application_name='pgbench' AND wait_event_type='Lock'")))
                        time.sleep(.08)
                    http.result()
                out,err = process.communicate()
                assert process.returncode == 0 and 'failed transactions: 0' in out, (out,err)
                for log in root.glob(prefix.name+".*"):
                    for row in csv.reader(log.read_text().splitlines(), delimiter=" "):
                        (writes if row[3]=="0" else reads).append(int(row[2])/1000)
                print("round",turn+1,stripes,"write p99 ms",percentile(writes[write_start:],.99),
                      "read p95 ms",percentile(reads[read_start:],.95),flush=True)
            for n,(w,r,ok,conflicts,waits) in observations.items():
                print(n, "writes",len(w),"p99 ms",percentile(w,.99), "reads",len(r),"SQL p95 ms",percentile(r,.95),
                      "HTTP 200",len(ok),"p95 ms",percentile(ok,.95),"HTTP 409",len(conflicts),
                      "max waiting sessions",max(waits), "mean waiting",round(sum(waits)/len(waits),2))
        finally:
            node.stop()
            sql("BEGIN;"+collapse+original+";COMMIT;")


if __name__ == "__main__":
    main()
