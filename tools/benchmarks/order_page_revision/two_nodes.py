"""Exercise the real order page and material routes on a disposable migrated clone."""
import argparse
import concurrent.futures
import contextlib
import http.client
import json
import math
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.parse import urlencode

PAGE = "/v1/mobile/admin/production-maps/order-page"
MATERIAL = "/v1/mobile/preparation/materials/warehouses"


class UnixHTTP(http.client.HTTPConnection):
    def __init__(self, path):
        super().__init__("localhost", timeout=35)
        self.path = path

    def connect(self):
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.settimeout(self.timeout)
        self.sock.connect(str(self.path))


class Node:
    def __init__(self, binary, directory, name, listen):
        self.path = directory / name
        env = os.environ.copy()
        env["ERP_BENCH_SOCKET"] = str(self.path)
        if listen:
            env["ERP_BENCH_LISTEN"] = "1"
        else:
            env.pop("ERP_BENCH_LISTEN", None)
        self.proc = subprocess.Popen([binary, "private_order_page_node", "--ignored"], env=env)
        try:
            for _ in range(800):
                if self.proc.poll() is not None:
                    raise RuntimeError("ERP test process exited")
                if self.path.exists():
                    self.tokens = json.loads(self.path.with_suffix(".sessions").read_bytes())
                    return
                time.sleep(.025)
            raise TimeoutError("ERP test socket")
        except BaseException:
            self.stop()
            raise

    def stop(self):
        self.proc.terminate()
        self.proc.wait(timeout=15)
        self.path.unlink(missing_ok=True)

    def request(self, method, path, user=0, data=None):
        headers = {"Authorization": "Bearer " + self.tokens[user], "Content-Type": "application/json"}
        with contextlib.closing(UnixHTTP(self.path)) as conn:
            conn.request(method, path, None if data is None else json.dumps(data), headers)
            response = conn.getresponse()
            body = response.read()
            return response.status, json.loads(body) if body else None

    def page(self, user=0, **query):
        params = {"view": "orders", "limit": 20, "projection": "orders_list_v1", "compression": "identity"}
        return self.request("GET", PAGE + "?" + urlencode(params | query), user)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True)
    parser.add_argument("--psql", default="psql")
    parser.add_argument("--catalog-only", action="store_true", help="Stop after the repeated parallel openings")
    args = parser.parse_args()
    def sql(statement):
        run = subprocess.run([args.psql, os.environ["ERP_ORDER_BENCH_URL"], "-XAtq",
                              "-v", "ON_ERROR_STOP=1", "-f", "-"], input=statement,
                             text=True, capture_output=True, check=True)
        return run.stdout.strip()
    assert sql("SELECT current_database()") == "erp_opt_clone"
    with tempfile.TemporaryDirectory(prefix="erp-nodes-") as root, contextlib.ExitStack() as stack:
        def start(name, listen):
            node = Node(args.binary, Path(root), name, listen)
            stack.callback(node.stop)
            return node
        a = start("listening", True)
        b = start("disconnected", False)
        marker = lambda item: {k:v for k,v in item.items() if k not in ("rev","version","epoch")}
        base = a.page()[1]
        second = b.page()[1]
        assert marker(base) == marker(second)
        for node, page in [(a,base),(b,second)]:
            control_clock = node.page(view="closed", projection="", compression="")[1]
            assert page["epoch"] == control_clock["epoch"] and page["rev"] == control_clock["rev"]
        assert base["epoch"] != second["epoch"]
        cursor = base["next_cursor"]
        assert marker(a.page(cursor=cursor)[1]) == marker(b.page(cursor=cursor)[1])
        assert b.page(user=1, cursor=cursor)[0] == 409
        template = "UPDATE mini_production_maps SET lifecycle_changed_at=clock_timestamp() WHERE id=(SELECT min(id) FROM mini_production_maps WHERE id LIKE 'template-%')"
        order = template.replace("'template-%'", "'zakaz-%'")
        sql("BEGIN;" + order + ";ROLLBACK")
        assert b.page(if_version=second["version"])[0] == 304
        sql(template)
        assert marker(a.page()[1]) == marker(b.page()[1]) == marker(base)
        nodes = [a,b]
        expected = [nodes[i%2].page(i, limit=20+i)[1] for i in range(10)]
        marker = lambda item: {k:v for k,v in item.items() if k not in ("rev","version","epoch","next_cursor")}
        latencies = []
        with concurrent.futures.ThreadPoolExecutor(10) as ex:
            for _ in range(4):
                sql(order)
                started = time.monotonic()
                def read(i):
                    status, body = nodes[i%2].page(i, limit=20+i)
                    elapsed = (time.monotonic()-started)*1000
                    assert status == 200 and marker(body) == marker(expected[i])
                    return elapsed
                work = [ex.submit(read, i) for i in range(10)]
                for _ in range(12):
                    sql(template)
                    time.sleep(.025)
                latencies.extend(f.result() for f in work)
        print("40 simultaneous openings under template writes; p50/p95 ms",
              *(round(sorted(latencies)[math.ceil(len(latencies)*q)-1],1) for q in (.5,.95)))
        if args.catalog_only:
            return
        assert a.page(cursor=cursor)[0] == b.page(cursor=cursor)[0] == 409
        base = b.page()[1]
        restart = start("restarted", False)
        assert restart.page(cursor=base["next_cursor"])[0] == 200
        assert marker(restart.page(cursor=base["next_cursor"])[1]) == marker(a.page(cursor=base["next_cursor"])[1])
        assert restart.page(if_version=base["version"])[0] == 200
        # Change two off-screen positions on an apparatus shared with this page.
        full = a.page(projection="", limit=10)[1]
        ids = json.dumps(full["order_ids"]).replace("'", "''")
        stations = sql("SELECT DISTINCT canonical_apparatus_id FROM mini_production_map_nodes "
                       f"WHERE map_id IN (SELECT jsonb_array_elements_text('{ids}'::jsonb))").splitlines()
        for station in stations:
            station = station.replace("'", "''")
            where = f" WHERE canonical_apparatus_id='{station}'"
            raw = sql("SELECT order_ids FROM mini_queue_sequences" + where)
            seq = json.loads(raw or "[]")
            hidden = [i for i, val in enumerate(seq) if val not in full["order_ids"]]
            if len(hidden) >= 2:
                break
        else:
            raise AssertionError("missing off-screen queue peers")
        i,j = hidden[:2]
        seq[i], seq[j] = seq[j], seq[i]
        def reorder(value):
            sql("UPDATE mini_queue_sequences SET revision=revision+1,order_ids='" +
                value.replace("'", "''") + "'::jsonb" + where)
        try:
            reorder(json.dumps(seq))
            assert a.page(projection="", limit=10, cursor=full["next_cursor"])[0] == 409
            assert b.page(projection="", limit=10, cursor=full["next_cursor"])[0] == 409
            assert marker(a.page(projection="", limit=10)[1]) == marker(b.page(projection="", limit=10)[1])
        finally:
            reorder(raw)
        transaction_checks(sql)
        mutation_checks(sql, a, b)
        warehouse_checks(sql, a, b)
        print("Cursor scope, conditional reads, rollback, restart and off-screen reorder passed.")

def transaction_checks(sql):
    ids = sql("SELECT id FROM mini_production_maps WHERE id LIKE 'zakaz-%' ORDER BY id LIMIT 2").splitlines()
    def update(id):
        return "UPDATE mini_production_maps SET lifecycle_changed_at=clock_timestamp() WHERE id='" + id.replace("'", "''") + "'"
    def version():
        return int(sql("SELECT sum(ticks) FROM mini_order_page_revision"))
    start = version()
    sql("BEGIN;" + update(ids[0]) + ";" + update(ids[1]) + ";COMMIT")
    assert version() == start + 1
    with concurrent.futures.ThreadPoolExecutor(1) as ex:
        first = ex.submit(sql, "SET application_name='accord-held-writer';BEGIN;" +
                          update(ids[0]) + ";SELECT pg_sleep(1.5);COMMIT")
        deadline = time.monotonic() + 3
        while sql("SELECT count(*) FROM pg_stat_activity WHERE application_name='accord-held-writer' AND wait_event='PgSleep'") != "1":
            assert time.monotonic() < deadline
            time.sleep(.01)
        sql(update(ids[1]))
        assert not first.done() and version() == start + 2
        first.result()
    assert version() == start + 3
    sql("BEGIN;" + update(ids[1]) + ";ROLLBACK")
    assert version() == start + 3
    print("One tick per transaction, reverse commit order and rollback passed.")


def mutation_checks(sql, a, b):
    def quote(value):
        return "'" + value.replace("'", "''") + "'"
    before = b.page()[1]
    first = before["order_ids"][0]
    clause = " WHERE id=" + quote(first)
    fields = ["lifecycle_status","closed_at","production_completed_at","lifecycle_changed_at","lifecycle_version"]
    original = json.loads(sql("SELECT to_jsonb(row_to_json(m)) FROM (SELECT " +
                              ",".join(fields) + " FROM mini_production_maps" + clause + ") m"))
    close = ("UPDATE mini_production_maps SET lifecycle_status='closed',closed_at=now(),"
             "production_completed_at=now(),lifecycle_changed_at=now(),lifecycle_version=lifecycle_version+1" + clause)
    sql("BEGIN;" + close + ";ROLLBACK")
    assert b.page(if_version=before["version"])[0] == 304
    try:
        sql(close)
        for node in (a,b):
            page = node.page()[1]
            assert page["total"] == before["total"]-1 and first not in page["order_ids"]
            assert node.page(cursor=before["next_cursor"])[0] == 409
    finally:
        sql("UPDATE mini_production_maps SET " + ",".join(
            k+"="+("NULL" if v is None else quote(str(v))) for k,v in original.items()) + clause)
    number = sql("""SELECT x FROM generate_series(8000,9999)x
        WHERE NOT EXISTS(SELECT FROM mini_production_maps WHERE id='zakaz-'||x::text)
        AND NOT EXISTS(SELECT FROM mini_pending_orders WHERE order_number=x::text) LIMIT 1""")
    ident = 'zakaz-'+number
    payload = dict(id=ident, telegram_user_id="trial", manager_name="Pending", created_at=17,
                   template=dict(product="Pending ERP trial", order_number=number))
    sql("INSERT INTO mini_pending_orders(id,order_number,telegram_user_id,payload_json,image_body) VALUES (" +
        ",".join(quote(v) for v in (ident, number, "trial", json.dumps(payload), "")) + ")")
    try:
        for node in (a,b):
            page = node.page()[1]
            assert ident in page["pending_ids"] and page["total"] == before["total"]+1
    finally:
        sql("DELETE FROM mini_pending_orders WHERE id="+quote(ident))
    assert b.page()[1]["total"] == before["total"]
    print("Rolled back and committed close, pending intake and delete passed.")


def warehouse_checks(sql, a, b):
    # Fresh private restore only. Do not overwrite an earlier trial's fixtures.
    assert sql("SELECT count(*) FROM mini_items WHERE code='ACCORD-BENCH-MAT'") == "0"
    sql("""BEGIN;
    INSERT INTO mini_system_users(id,role,name,phone) VALUES('probe-owner','tayyorlov_masteri','ERP test','998900099901');
    INSERT INTO mini_warehouses(id,name) VALUES('accord-trial-a','Trial A'),('accord-trial-b','Trial B'),('accord-trial-c','Trial C');
    INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
        SELECT 'warehouse',name,name,'tayyorlov_masteri','probe-owner' FROM mini_warehouses WHERE id LIKE 'accord-trial-%';
    INSERT INTO mini_items(code,name,uom,item_group,payload_json) VALUES('ACCORD-BENCH-MAT','Warehouse test','kg',
        (SELECT i.item_group FROM mini_items i JOIN mini_preparation_materials m ON m.item_code=i.code LIMIT 1),'{}');
    INSERT INTO mini_preparation_materials(item_code,owner_ref,name_key,warehouse_name)
        VALUES('ACCORD-BENCH-MAT','probe-owner','warehouse test','Trial A');
    INSERT INTO mini_preparation_material_warehouse_scopes(item_code,warehouse_id,scope_kind,created_by_role,created_by_ref)
        VALUES('ACCORD-BENCH-MAT','accord-trial-a','exclusive','tayyorlov_masteri','probe-owner');
    COMMIT;""")
    path = MATERIAL + "?item_code=ACCORD-BENCH-MAT"
    status, options = a.request("GET", path, 10)
    assert status == 200, (status, options)
    version = options["warehouse_version"]
    def update(node, dest, rev, key, user=10):
        return node.request("PATCH", MATERIAL, user, dict(item_code="ACCORD-BENCH-MAT", warehouses=[dest],
                                                         expected_version=rev, request_id=key))
    with concurrent.futures.ThreadPoolExecutor(2) as ex:
        one = ex.submit(update, a, "Trial B", version, "req-b")
        two = ex.submit(update, b, "Trial C", version, "req-c")
        results = [one.result(), two.result()]
        assert sorted(x[0] for x in results) == [200,409], results
        idx = next(i for i,r in enumerate(results) if r[0] == 200)
        winner = results[idx]
        dest, key = [("Trial B","req-b"),("Trial C","req-c")][idx]
        u = ex.submit(update, a, "Trial A", winner[1]["warehouse_version"], "back")
        v = ex.submit(update, b, "Trial A", winner[1]["warehouse_version"], "back")
        restored = u.result()
        assert restored[0] == 200 and restored == v.result()
    assert restored[1]["warehouse_version"] != version
    assert update(b, dest, version, key) == winner
    assert update(b, "Trial A", version, key)[0] == 409
    assert update(a, dest, version, "old-screen")[0] == 409
    assert update(b, dest, version, key, user=11)[0] in (403,404)
    assert b.request("GET",path,10)[1]["warehouse_version"] == restored[1]["warehouse_version"]
    assert sql("SELECT count(*) FROM mini_material_warehouse_receipts WHERE owner_ref='probe-owner'") == "2"
    print("Two-process PATCH, retry, ABA, owner scope and two committed receipts passed.")


if __name__ == "__main__":
    main()
