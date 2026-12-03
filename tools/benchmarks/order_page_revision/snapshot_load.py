"""Exercise first reads while atomic close/intake/queue changes alternate on a private clone."""
import argparse
import concurrent.futures
import contextlib
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time

from two_nodes import Node


def literal(value):
    return "'" + str(value).replace("'", "''") + "'"


class Writer:
    def __init__(self, psql):
        self.proc = subprocess.Popen([psql, os.environ["ERP_ORDER_BENCH_URL"], "-XqAt",
                                      "-v", "ON_ERROR_STOP=1"], stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, text=True, bufsize=1)

    def sql(self, statement):
        self.proc.stdin.write(statement + "\n" + chr(92) + "echo __done__\n")
        self.proc.stdin.flush()
        rows = []
        for line in self.proc.stdout:
            if line.rstrip() == "__done__":
                return rows
            rows.append(line.rstrip())
        raise RuntimeError("isolated database writer exited")

    def close(self):
        self.proc.stdin.close()
        self.proc.wait(timeout=5)

    def setup(self, first):
        assert self.sql("SELECT current_database();") == ["erp_opt_clone"]
        order = literal(first)
        number, = self.sql("""SELECT n FROM generate_series(8000,9999)n
            WHERE NOT EXISTS(SELECT FROM mini_production_maps WHERE id='zakaz-'||n::text)
            AND NOT EXISTS(SELECT FROM mini_pending_orders WHERE order_number=n::text) LIMIT 1;""")
        ident = literal("zakaz-" + number)
        payload = literal(json.dumps(dict(id="zakaz-"+number, telegram_user_id="trial", manager_name="Pending",
                                         created_at=17, template=dict(product="Snapshot test", order_number=number))))
        self.sql(f"""CREATE TEMP TABLE orig AS SELECT id,lifecycle_status,closed_at,production_completed_at,
                lifecycle_changed_at,lifecycle_version FROM mini_production_maps WHERE id={order};
            CREATE TEMP TABLE seq AS SELECT canonical_apparatus_id,order_ids,revision,
              jsonb_set(jsonb_set(order_ids,'{{0}}',order_ids->1),'{{1}}',order_ids->0) AS swapped
              FROM mini_queue_sequences WHERE jsonb_array_length(order_ids)>1
              ORDER BY jsonb_array_length(order_ids) DESC LIMIT 1;
            CREATE FUNCTION pg_temp.flip(shut boolean) RETURNS void LANGUAGE plpgsql AS $body$
            BEGIN
              IF shut THEN
                UPDATE mini_production_maps SET lifecycle_status='closed',closed_at=now(),
                  production_completed_at=now(),lifecycle_changed_at=now(),lifecycle_version=lifecycle_version+1 WHERE id={order};
                INSERT INTO mini_pending_orders(id,order_number,telegram_user_id,payload_json,image_body)
                  VALUES ({ident},{literal(number)},'trial',{payload},'');
              ELSE
                UPDATE mini_production_maps m SET (lifecycle_status,closed_at,production_completed_at,
                  lifecycle_changed_at,lifecycle_version)=(o.lifecycle_status,o.closed_at,o.production_completed_at,
                  o.lifecycle_changed_at,o.lifecycle_version) FROM orig o WHERE m.id=o.id;
                DELETE FROM mini_pending_orders WHERE id={ident};
              END IF;
              UPDATE mini_queue_sequences s SET order_ids=CASE WHEN shut THEN q.swapped ELSE q.order_ids END,
                revision=s.revision+1 FROM seq q WHERE s.canonical_apparatus_id=q.canonical_apparatus_id;
            END $body$;
            SELECT 1/(count(*)::int) FROM seq;""")

    def flip(self, shut):
        self.sql("SELECT pg_temp.flip(" + ("true" if shut else "false") + ");")


def signature(body):
    # Versions, cursors and principal IDs change with the request. Include all
    # business fields, including the complete order and pending row payloads.
    content = {k:v for k,v in body.items() if k not in ("epoch","rev","version","next_cursor","scope")}
    return hashlib.sha256(json.dumps(content,sort_keys=True,separators=(",",":")).encode()).digest()


def percentile(values, fraction):
    return round(sorted(values)[math.ceil(len(values)*fraction)-1], 2) if values else None


def run(args, clients, writer, node):
    status, original = node.page()
    assert status == 200
    writer.flip(True)
    try:
        status, changed = node.page()
        assert status == 200 and changed["total"] == original["total"]
        assert changed["order_ids"] != original["order_ids"]
    finally:
        writer.flip(False)
    valid = {signature(original)} if args.steady else {signature(original), signature(changed)}
    stop = threading.Event()
    def write():
        times = []
        target = time.monotonic()
        closed = False
        try:
            while not stop.is_set():
                started = time.monotonic()
                writer.flip(not closed)
                closed = not closed
                times.append((time.monotonic()-started)*1000)
                target += 1/args.rate
                stop.wait(max(0, target-time.monotonic()))
        finally:
            if closed:
                writer.flip(False)
        return times
    def read(user):
        results = []
        for _ in range(user, args.count, clients):
            if args.cold:
                writer.sql("UPDATE mini_order_page_revision SET ticks=ticks+1 WHERE bucket=0;")
            started = time.monotonic()
            code, body = node.page(user=user)
            results.append((code,(time.monotonic()-started)*1000,
                            code==200 and (signature(body) not in valid or
                            json.loads(body["scope"])[1] != f"bench-reader-{user}")))
        return results
    with concurrent.futures.ThreadPoolExecutor(clients+1) as ex:
        load = None if args.steady else ex.submit(write)
        began = time.monotonic()
        try:
            tasks=[ex.submit(read,user) for user in range(clients)]
            results=[row for task in tasks for row in task.result()]
        finally:
            stop.set()
        writes=[] if load is None else load.result()
        elapsed=time.monotonic()-began
    ok=[ms for code,ms,_ in results if code==200]
    print(json.dumps(dict(clients=clients, opens=len(results), ok=len(ok),
          conflicts=sum(code==409 for code,_,_ in results), mixed=sum(bad for _,_,bad in results),
          other=sum(code not in (200,409) for code,_,_ in results), p50_ok_ms=percentile(ok,.5), p95_ok_ms=percentile(ok,.95),
          p95_attempt_ms=percentile([ms for _,ms,_ in results],.95), write_p99_ms=percentile(writes,.99),
          transactions=len(writes), transactions_s=round(len(writes)/elapsed,2))),flush=True)


def compare_pages(before, after):
    count = 0
    for projection in ("orders_list_v1", ""):
        for search in ("", "bosma"):
            cursors = ["", ""]
            while True:
                data = []
                for index, node in enumerate((before, after)):
                    code, body = node.page(projection=projection, search=search, cursor=cursors[index])
                    assert code == 200, (code, body.get("error"))
                    cursors[index] = body.get("next_cursor")
                    data.append(body)
                assert data[0]["scope"] == data[1]["scope"]
                assert signature(data[0]) == signature(data[1]), (projection, search, count)
                assert bool(cursors[0]) == bool(cursors[1])
                count += 1
                if not cursors[0]:
                    break
    # Old and new nodes use different public process clocks, but the same
    # principal and projection can continue on the other node after rollout.
    _, old_first = before.page()
    _, new_first = after.page()
    for node, cursor in ((after, old_first["next_cursor"]), (before, new_first["next_cursor"])):
        code, next_page = node.page(cursor=cursor)
        assert code == 200 and next_page["offset"] == 20
        assert node.page(user=1, cursor=cursor)[0] == 409
    assert after.page(if_version=old_first["version"])[0] == 200
    print(json.dumps(dict(http_pages_matched=count, cross_version_cursors=2)), flush=True)


def live_checks(nodes, writer, rate):
    # Use the same WebSocket protocol, handshake and frame decoder as the
    # existing loopback benchmark, against two isolated real Axum routers.
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
    from order_stream_benchmark import WS
    query = {"protocol": "page_delta_v1", "pages": json.dumps([{
        "id": "orders", "view": "orders", "projection": "orders_list_v1", "length": 40
    }])}
    stop = threading.Event()
    def writes():
        closed = False
        count = 0
        try:
            while not stop.is_set():
                writer.flip(not closed)
                closed = not closed
                count += 1
                stop.wait(1/rate)
        finally:
            if closed:
                writer.flip(False)
        return count
    def connect(node):
        with contextlib.closing(WS(18091, node.tokens[0], query, unix_path=node.path)) as client:
            _, ready = client.event(timeout=20)
            assert ready["type"] == "page_window_ready" and ready["window"] == "orders", ready.get("type")
            assert ready["version"] and ready["epoch"]
            return ready["epoch"]
    with concurrent.futures.ThreadPoolExecutor(3) as ex:
        load = ex.submit(writes)
        try:
            readers = [ex.submit(connect, node) for node in nodes]
            epochs = [reader.result() for reader in readers]
            assert len(set(epochs)) == 2
        finally:
            stop.set()
        count = load.result()
        assert count > 0
        print(json.dumps(dict(live_nodes=2, window_rows=40, concurrent_commits=count)), flush=True)


if __name__ == "__main__":
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--binary",required=True)
    ap.add_argument("--psql",default="psql")
    ap.add_argument("--rate",type=float,default=100)
    ap.add_argument("--count",type=int,default=1000)
    ap.add_argument("--clients",type=int,nargs="+",default=[1,10],choices=range(1,11))
    ap.add_argument("--cold", action="store_true", help="Advance the committed revision before each timed single-user read")
    ap.add_argument("--steady", action="store_true", help="Measure successful requests at a stable revision")
    ap.add_argument("--reference-binary", help="Compare all HTTP pages and their full business payloads with this build")
    ap.add_argument("--live-only", action="store_true", help="Stage a real two-page WebSocket window on two nodes during commits")
    args=ap.parse_args()
    if args.cold:
        if args.clients != [1]:
            ap.error("--cold requires --clients 1")
        args.steady=True
    if args.rate <= 0 or args.count <= 0:
        ap.error("rate and count must be positive")
    with tempfile.TemporaryDirectory(prefix="catalog-load-") as folder, contextlib.ExitStack() as stack:
        node=Node(args.binary,Path(folder),"load",False)
        stack.callback(node.stop)
        if args.reference_binary:
            reference=Node(args.reference_binary,Path(folder),"reference",False)
            stack.callback(reference.stop)
            compare_pages(reference,node)
            raise SystemExit(0)
        writer=Writer(args.psql)
        stack.callback(writer.close)
        code,body=node.page()
        assert code==200, (code,body.get("error"))
        writer.setup(body["order_ids"][0])
        if args.live_only:
            listener=Node(args.binary,Path(folder),"listener",True)
            stack.callback(listener.stop)
            live_checks([node,listener],writer,args.rate)
        else:
            for clients in args.clients:
                run(args,clients,writer,node)
