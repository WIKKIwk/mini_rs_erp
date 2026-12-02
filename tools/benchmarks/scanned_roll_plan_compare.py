"""Compare two compiled scanned_roll_plan_bench examples on a private PostgreSQL server."""
import argparse
import csv
import os
import re
import subprocess
import uuid
from collections import defaultdict
from datetime import datetime
from pathlib import Path
from urllib.parse import urlencode


def command(*args):
    return subprocess.run(args, text=True, check=True, stdout=subprocess.PIPE).stdout


def lock_means(lines):
    # Track the first order lock only. Saving an edited map reacquires it.
    stamp = re.compile(r"^(\S+ \S+) \S+ \[(\d+)\] (.*)")
    acquired, cases, durations = {}, {}, defaultdict(list)
    for line in lines:
        record = stamp.match(line)
        if not record:
            continue
        time, pid, message = record.groups()
        if " execute " in message and ": SELECT pg_advisory_xact_lock(" in message:
            acquired.setdefault(pid, datetime.fromisoformat(time))
        elif pid in acquired:
            case = re.search(r"Parameters: \$1 = 'mini-rs-erp:production-map:order:bench-(\w+)'", message)
            if case:
                cases[pid] = case.group(1)
            elif message.endswith(("statement: COMMIT", "statement: ROLLBACK")):
                elapsed = datetime.fromisoformat(time) - acquired.pop(pid)
                durations[cases.pop(pid)].append(elapsed.total_seconds() * 1_000_000)
    return durations


def trial(binary, template, log):
    name = "roll_bench_run_" + uuid.uuid4().hex
    command("createdb", "-T", template, name)
    try:
        if log:
            command("psql", "-Xq", "-v", "ON_ERROR_STOP=1", "-d", name, "-c",
                    f"ALTER DATABASE {name} SET log_min_duration_statement=0")
            start = log.stat().st_size
        options = urlencode({"host": os.environ["PGHOST"], "port": os.environ["PGPORT"]})
        env = dict(os.environ, SCAN_PLAN_BENCH_URL=f"postgresql:///{name}?{options}")
        output = subprocess.run([binary, "run"], env=env, check=True, text=True,
                                stdout=subprocess.PIPE).stdout.splitlines()
        locks = {}
        if log:
            with log.open("rb") as stream:
                stream.seek(start)
                locks = lock_means(stream.read().decode().splitlines())
        rows = []
        for line in output:
            fields = line.split(",")
            if fields[0] == "result":
                _, case, samples, reads, p50, p95 = fields
                lock_mean = ""
                if log:
                    # The example runs 16 untimed warmups before each 200 samples.
                    assert len(locks[case]) == int(samples) + 16, (case, len(locks[case]))
                    lock_mean = round(sum(locks[case][16:]) / int(samples), 1)
                rows.append([case, samples, reads, p50, p95, lock_mean])
        assert len(rows) == 5
        return rows
    finally:
        command("dropdb", name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--server-log", type=Path, help="separate lock sampling run")
    parser.add_argument("--pairs", type=int, default=6)
    args = parser.parse_args()
    if not Path(os.environ["PGHOST"]).is_absolute():
        parser.error("PGHOST must be the private server's Unix socket directory")
    with args.output.open("x", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["catalog_rows", "pair", "build", "case", "samples", "catalog_selects",
                         "p50_us", "p95_us", "mean_order_lock_us"])
        for template in ("roll_bench", "roll_bench_large"):
            size = command("psql", "-XAt", "-d", template, "-c",
                           "SELECT count(*) FROM mini_calculate_materials").strip()
            for pair in range(1, args.pairs + 1):
                builds = [("before", args.before), ("after", args.after)]
                if pair % 2 == 0:
                    builds.reverse()
                for build, binary in builds:
                    rows = trial(binary.resolve(), template, args.server_log)
                    writer.writerows([[size, pair, build, *row] for row in rows])
                    stream.flush()


if __name__ == "__main__":
    main()
