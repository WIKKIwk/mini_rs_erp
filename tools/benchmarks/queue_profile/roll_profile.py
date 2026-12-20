"""Pair the ERP and Flutter probes by socket, revision and station."""
import json
from pathlib import Path
import sys

from roll_metrics import check, collect, sizes, stats


def unique(table, key, value):
    check(key not in table, 'duplicate sample')
    table[key] = value


def intervals(start, commit, marks, frame, client):
    rev, peer, entry, locked, read, ready, record, actor, checks, acc1, acc2, auth, sink, a, b, framed, flush, j, size = frame
    local, linked, step, window, version, arrival, returned, parsed, received, applied = client
    check((linked, version, window) == (peer, rev, j), 'mismatched socket/window')
    check(checks == 2 and 0 <= acc1 <= actor-ready and 0 <= acc2 <= auth-actor, 'account checks')
    check(entry <= locked <= read <= ready and sink <= framed <= flush
          and (a == b == 0 or sink <= a <= b <= framed), 'invalid send')
    building, built, encoded = [marks[(rev, name + str(j))] for name in ('building', 'built', 'encoded')]
    # The feed lock can overlap window construction. The kernel can deliver
    # a frame before the sending task returns from flush. Keep both separate.
    boundaries = dict(call=start, commit=commit, wake=building, build=built, encode=encoded,
                      dispatch=ready, session=record, account=actor, authorize=auth, sink=sink,
                      frame=framed, string=arrival, decode_call=returned, decoded=parsed,
                      event=received, apply=applied)
    parts = {}
    previous = start
    for key, end in boundaries.items():
        check(end >= previous, 'clock order at ' + key)
        if key != 'call':
            parts[key] = end-previous
        previous = end
    check(sum(parts.values()) == applied-start, 'incomplete path')
    return dict(group=None, path=parts, total=applied-start, flush_at=flush-start,
                callback_at=arrival-start, post_string=applied-arrival, feed_wait=locked-entry,
                auth=auth-ready, account_wait=acc1+acc2, deflate=b-a,
                flush=flush-framed, bytes=size)


def millis(us):
    return round(us/1000, 3)


def detail(row):
    return dict(group=row['group'], total=millis(row['total']),
                path={k: millis(v) for k, v in row['path'].items()},
                flush_at=millis(row['flush_at']), bytes=row['bytes'])


def summarize(rows, ticks, start, end):
    slow = max(rows, key=lambda r: r['total'])
    by_group = {}
    for group in range(4):
        members = [r for r in rows if r['group'] == group]
        gaps = [b-a for a, b in zip(ticks[group], ticks[group][1:]) if a < end and b > start]
        by_group[group] = dict(max_tick_gap=millis(max(gaps, default=0)),
                               apply=stats(r['total'] for r in members),
                               post_string_sum=millis(sum(r['post_string'] for r in members)))
    timings = {k: stats(r[k] for r in rows) for k in (
        'total', 'auth', 'account_wait', 'deflate', 'flush', 'flush_at', 'callback_at', 'post_string')}
    return dict(slowest=detail(slow), clients=by_group, **timings)


def profile(d, count=333):
    def get(k):
        return json.loads((d/k).read_text())

    _, summary = collect(d, count)
    steps = get('config')['steps']
    commits = get('results')['commits']
    sends, marks, active = {}, {}, {}
    for line in (d/'markers').read_text().splitlines():
        if line.startswith('qps '):
            frame = json.loads(line[4:])
            rev, peer, station = frame[0], frame[1], frame[17]
            unique(sends, (peer, rev, station), frame)
        else:
            tag, stamp, name, rev = line.split()
            check(tag == 'qp', 'marker format')
            # One feed owner per window. A temporary pause can bump
            # the revision during the build. Bind the start to its result.
            j = name[-1]
            if name.startswith('building'):
                unique(active, j, (int(rev), int(stamp)))
                continue
            if name.startswith('built'):
                observed, begin = active.pop(j)
                check(int(rev)-observed in (0, 1), 'build revision')
                unique(marks, (int(rev), 'building'+j), begin)
            unique(marks, (int(rev), name), int(stamp))
    check(not active, 'unfinished build')
    check(len(sends) == summary['frames'], 'missing server frames')
    pairs, clients = {}, {}
    ticks = [get(f'ticks{g}') for g in range(4)]
    for group in range(4):
        for client in get(f'trace{group}'):
            local, peer, i, station, rev = client[:5]
            check(pairs.setdefault((group, local), peer) == peer, 'socket changed')
            unique(clients, (group, local, i, station), client)
    check(len(set(pairs.values())) == len(pairs) == sum(sizes(count))+1, 'socket reused')
    per_write = []
    for i, step in enumerate(steps):
        start, ack = get(f'http{i}')
        ui = get(f'ui{i}')
        rows = [[], []]
        for group in range(4):
            data = get(f'fan{group}_{i}') if group else [ui]
            for local, rev, first, second, *_ in data:
                for j, applied in enumerate((first, second)):
                    client = clients.pop((group, local, i, j))
                    check(applied == client[-1] and rev == client[4], 'client time mismatch')
                    frame = sends.pop((client[1], rev, j))
                    result = intervals(start, commits[i], marks, frame, client)
                    result['group'] = group
                    rows[j].append(result)
        per_write.append(dict(number=i+1, name=step['name'], http=millis(ack-start),
                              windows=[summarize(window, ticks, start,
                                                 start+max(r['total'] for r in window)) for window in rows]))
    check(not clients and not sends, 'extra frame')
    return dict(wave=summary, writes=per_write)


if __name__ == '__main__':
    print(json.dumps([profile(Path(d), json.loads((Path(d)/'count').read_text())) for d in sys.argv[1:]], indent=2))
