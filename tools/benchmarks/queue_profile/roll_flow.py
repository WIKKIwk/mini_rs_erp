"""Drive a disposable, local V2 roll-flow test. PostgreSQL reads only."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

import psutil
import psycopg


def require(valid, reason):
    if not valid:
        raise ValueError(reason)


def plan(inputs):
    rows = []
    visible = ['in_progress', 'pending']

    def add(name, action, state, station=0, pair=None):
        visible[station] = None if state == 'completed' else state
        rows.append(dict(name=name, action=action, state=state, station=station,
                         visible=visible.copy(), input=pair, scan=station == 1 or pair is not None))

    for cycle, pair in enumerate([None, *inputs]):
        if pair:
            add('input_start', 'start', 'in_progress', pair=pair)
        add('temporary_pause', 'pause', 'paused')
        add('resume_pause', 'resume', 'in_progress')
        add('roll', 'pause', 'paused')
        add('qr_merge' if cycle else 'qr_start', 'merge' if cycle else 'start', 'in_progress', 1)
        add('resume_roll', 'resume', 'in_progress')
        add('finish', 'complete', 'pending' if cycle < len(inputs) else 'completed')
    return rows


def read(file):
    return json.loads(file.read_text())


def wait(directory, *names, timeout=35):
    end = time.monotonic() + timeout
    while not all((directory / name).is_file() for name in names):
        require(not (directory / 'abort').exists(), 'client aborted')
        require(time.monotonic() < end, 'timeout at ' + names[0])
        time.sleep(.002)


def sockets(server):
    rows = subprocess.check_output([
        'lsof', '-nP', '-a', '-p', str(server.pid), '-iTCP:18932', '-sTCP:ESTABLISHED', '-Fn'
    ], text=True)
    return sum(line.startswith('n127.0.0.1:18932->') for line in rows.splitlines())


def resources(db, server):
    calls, ms = db.execute("""
        SELECT sum(calls),sum(total_exec_time) FROM pg_stat_statements
        WHERE userid='mini_rs_erp'::regrole
          AND dbid=(SELECT oid FROM pg_database WHERE datname=current_database())
    """).fetchone()
    return [int(calls), ms, sum(server.cpu_times()[:2]), server.memory_info().rss]


class Check:
    def __init__(self, db, cfg):
        self.db = db
        self.order = cfg['id']
        self.apps = [cfg['app'], cfg['cut']]
        self.refs = [cfg['ref'], cfg['cutRef']]
        self.sessions = [cfg['session'], None]
        self.inputs = [self.session(0)[2], None]
        self.latest = self.event()[0]
        self.batches = self.count()
        self.new_outputs = set()
        require(self.session(0)[:2] == ('active', self.refs[0]), 'not the assigned operator')
        require(self.batch(self.inputs[0])[:2] == ('in_use', cfg['session']), 'initial input')

    def one(self, query, *params):
        row = self.db.execute(query, params).fetchone()
        require(row is not None, 'missing fixture row')
        return row

    def event(self):
        return self.one("""SELECT id,action,to_state,actor_ref,canonical_apparatus_id,
            (extract(epoch FROM pg_xact_commit_timestamp(xmin))*1000000)::bigint
            FROM mini_queue_action_events WHERE order_id=%s ORDER BY id DESC LIMIT 1""", self.order)

    def count(self):
        return self.one('SELECT count(*) FROM mini_progress_batches WHERE order_id=%s', self.order)[0]

    def session(self, j):
        return self.one("""SELECT status,worker_ref,payload_json->>'input_progress_batch_id'
            FROM mini_order_run_sessions WHERE order_id=%s AND canonical_apparatus_id=%s AND session_id=%s""",
                        self.order, self.apps[j], self.sessions[j])

    def batch(self, bid):
        return self.one("""SELECT wip_status,nullif(used_by_session_id,''),qr_payload,
            session_id,action,produced_qty,finished_goods_meter,finished_goods_kg,bobina_kg
            FROM mini_progress_batches WHERE batch_id=%s AND order_id=%s""", bid, self.order)

    def scanned(self, pair):
        require(self.batch(pair[0])[:3] == ('waiting', None, pair[1]), 'QR changed or already taken')
        require(self.event()[0] == self.latest and self.count() == self.batches, 'lookup wrote progress')

    def validate(self, step, pair, output):
        j, name = step['station'], step['name']
        event_id, action, state, actor, station, commit = self.event()
        require(event_id > self.latest and self.one("""SELECT count(*) FROM mini_queue_action_events
            WHERE order_id=%s AND id>%s""", self.order, self.latest)[0] == 1, 'event count')
        self.latest = event_id
        expected = 'detach_roll' if name == 'roll' else step['action']
        require((action, state, actor, station) == (expected, step['state'], self.refs[j], self.apps[j]),
                'unexpected queue event')
        require(self.one("""SELECT state FROM mini_queue_states
            WHERE order_id=%s AND canonical_apparatus_id=%s""", self.order, station)[0] == state, 'queue state')
        if pair:
            status, owner, qr = self.batch(pair[0])[:3]
            require(status == 'in_use' and qr == pair[1] and owner, 'QR not claimed')
            if action == 'start':
                self.sessions[j] = owner
            else:
                require(owner == self.sessions[j] and self.batch(self.inputs[j])[0] == 'processed',
                        'merge broke session or input lineage')
            self.inputs[j] = pair[0]
        status, worker, _ = self.session(j)
        want = {'temporary_pause': 'paused', 'roll': 'roll_detached', 'finish': 'completed'}
        require(status == want.get(name, 'active') and worker == actor, 'session transition')
        if output:
            bid, qr = output
            require(bid not in self.new_outputs, 'output duplicated')
            self.new_outputs.add(bid)
            require(self.batch(bid) == ('waiting', None, qr, self.sessions[j], expected, 100, 100, 5, 1),
                    'incorrect output or measurement')
            self.batches += 1
        require(self.count() == self.batches, 'unexpected batch change')
        if j == 0:
            require(self.batch(self.inputs[0])[0] == ('processed' if name == 'finish' else 'in_use'),
                    'input ownership')
        return commit


def collect(directory, cfg, db, server, count):
    sizes = count if isinstance(count, list) else [count]*3
    require(len(sizes) == 3 and all(type(n) is int and n > 0 for n in sizes), 'three positive groups')
    order = cfg['id']
    inputs = db.execute("""SELECT batch_id,qr_payload FROM mini_progress_batches
        WHERE order_id=%s AND canonical_next_apparatus_id=%s AND wip_status='waiting'
        ORDER BY created_at,batch_id""", (order, cfg['app'])).fetchall()
    require(len(inputs) == 5, 'requires one active input and five waiting')
    steps = plan(inputs)
    check = Check(db, cfg)
    (directory / 'config').write_text(json.dumps(dict(cfg, steps=steps)))
    (directory / 'count').write_text(json.dumps(count))
    wait(directory, 'worker0', 'worker1', 'admin', 'fan1', 'fan2', 'fan3', timeout=160)
    require(all(read(directory / f'fan{i}')[1] == sizes[i-1] for i in (1, 2, 3)), 'client groups')
    connections = [sockets(server)]
    require(connections[0] >= 1 + sum(sizes), 'not enough sockets')
    print('subscribers ready', 1 + sum(sizes), flush=True)
    samples = [resources(db, server)]
    records = []
    for i, step in enumerate(steps):
        print(i, step['name'], flush=True)
        (directory / f'prepare{i}').touch()
        wait(directory, f'prepared{i}')
        pair = None
        if step['scan']:
            pair = step['input'] or read(directory / f'roll{i-1}')
            check.scanned(pair)
        (directory / f'go{i}').touch()
        wait(directory, f'http{i}')
        output = read(directory / f'roll{i}') if step['name'] in ('roll', 'finish') else None
        commit = check.validate(step, pair, output)
        wait(directory, f'ui{i}', *[f'fan{g}_{i}' for g in (1, 2, 3)])
        samples.append(resources(db, server))
        records.append(commit)
    connections.append(sockets(server))
    require(min(connections) >= 1 + sum(sizes), 'lost sockets')
    require(len(check.new_outputs) == 12, 'roll count')
    (directory / 'results').write_text(json.dumps(dict(
        commits=records, sockets=connections, samples=samples)))
    (directory / 'done').touch()


def run(count):
    root = Path(os.environ['PGHOST'])
    require(root.parent == Path('/tmp') and root.name.startswith('accord-flow.') and
            not root.is_symlink() and root.stat().st_mode & 0o077 == 0, 'private fixture required')
    directory = Path((root / 'current').read_text().strip())
    require(directory.parent == root and directory.name.startswith('wave') and
            not directory.is_symlink(), 'invalid wave')
    server = psutil.Process(int((root / 'erp.pid').read_text()))
    require(Path(server.exe()).resolve() == (root / 'mini_rs_erp').resolve() and
            Path(server.cwd()).resolve() == root.resolve(), 'wrong ERP')
    try:
        with psycopg.connect(host=str(root), port=55492, user='wikki', dbname='bench_order_stream_v2',
                             autocommit=True, options='-c default_transaction_read_only=on') as db:
            require(db.execute('show data_directory').fetchone()[0] == str(root / 'pg'), 'wrong PG')
            collect(directory, read(root / 'flow'), db, server, count)
    except BaseException:
        (directory / 'abort').touch()
        raise


if __name__ == '__main__':
    os.umask(0o077)
    run(json.loads(sys.argv[1]))
