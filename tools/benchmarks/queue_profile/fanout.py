"""Join per-socket ERP timing markers to a V2 queue probe with peers.patch."""
import json
import math
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median
import sys


def check(ok, error):
    if not ok:
        raise ValueError(error)


def ordered(*points):
    return all(a <= b for a, b in zip(points, points[1:]))


def stats(seq):
    values = sorted(seq)
    return [round(v / 1000, 4) for v in (
        median(values), values[math.ceil(.95 * len(values)) - 1], values[-1])]


def markers(folder):
    frames, stages = {}, defaultdict(list)
    for line in (folder / 'markers').read_text().splitlines():
        if line.startswith('qps '):
            revision, peer, *points = json.loads(line[4:])
            key = (revision, peer)
            check(key not in frames and len(points) == 15, 'duplicate or invalid send')
            frames[key] = points
        elif line.startswith('qp '):
            _, at, stage, revision = line.split()
            stages[stage].append((int(at), int(revision)))
    return frames, stages


def profile(folder):
    def read(key):
        return json.loads((folder / key).read_text())

    check((folder / 'done').exists() and not (folder / 'abort').exists(), 'incomplete')
    check('All tests passed' in (folder / 'flutter.log').read_text(), 'client failure')
    check((folder / 'bytes').read_text().strip() == 'skip', 'byte accounting enabled')
    data = read('results')
    check(len(data['commits']) == len(data['notify']) == 22, 'commit count')
    check(data['kinds'] == ['queue'] * 22 and min(data['connections']) >= 1000, 'fixture')
    sizes = [1] + [read(f'fan{g}')[1] for g in range(1, 4)]
    check(sum(sizes) == 1000, 'subscriber count')
    mappings = [read(f'peers{g}') for g in range(4)]
    peers = [dict(rows) for rows in mappings]
    check(all(len(p) == len(rows) for p, rows in zip(peers, mappings)), 'repeated local ID')
    frames, stages = markers(folder)
    traced = any(peers)
    if traced:
        check(len(frames) == 22000, 'missing send')
        check(len({p for group in peers for p in group.values()}) == 1000, 'peer collision')
        for size, group in zip(sizes, peers):
            check(set(group) == set(range(1, size + 1)), 'missing server peer')
    else:
        check(not frames and not stages, 'missing client mapping')
    details = defaultdict(list)
    by_size = defaultdict(lambda: defaultdict(list))
    paths, totals, checks = [], [], Counter()
    early = 0
    last = 0
    previous = None
    for i in range(22):
        begin, ack, ok = read(f'http{i}')
        commit, (notify, verified) = data['commits'][i], data['notify'][i]
        check(ok and last <= begin < ack and ordered(begin, commit, notify, verified),
              'action order')
        ui = read(f'ui{i}')
        rev = ui[3]
        check(previous is None or rev == previous + 1, 'revision gap')
        previous = rev
        check(ui[4] >= ui[1], 'widget pump order')
        last = max(ui[4], ack, verified)
        flushes = []
        if traced:
            def stamp(stage):
                hits = [at for at, version in stages[stage] if version == rev and begin <= at <= ui[0]]
                check(len(hits) == 1, 'missing or repeated ' + stage)
                return hits[0]

            encoded = stamp('encoded')
            built = stamp('built')
            check(ordered(commit, built, encoded), 'delta before commit')
        for g, size in enumerate(sizes):
            rows = [ui[:4] + ui[5:]] if not g else read(f'fan{g}_{i}')
            check(len(rows) == size and {r[4] for r in rows} == set(range(1, size + 1)),
                  'duplicate or missing local peer')
            for event, applied, length, version, local, arrival, decoded, counted, returned in rows:
                check(version == rev and length == 0, 'bad frame')
                check(ordered(commit, arrival, returned, decoded, event, applied, counted),
                      'client timestamps')
                last = max(last, applied)
                if i >= 2:
                    totals.append(applied - begin)
                if not traced:
                    continue
                key = (rev, peers[g][local])
                check(key in frames, 'unmatched send')
                (entry, locked, read_at, ready, record, actor, calls, first, second, auth,
                 send, a, b, framed, flushed) = frames.pop(key)
                check(ordered(entry, locked, read_at, ready, record, actor, auth, send, framed, flushed),
                      'server timestamps')
                check(ordered(encoded, ready, framed, arrival), 'delivery order')
                check(a == b == 0 or ordered(send, a, b, framed), 'deflate order')
                check(0 <= first <= actor - record and 0 <= second <= auth - actor, 'account wait')
                if i < 2:
                    continue
                flushes.append(flushed)
                checks[calls] += 1
                # The receiving process can run before the sender resumes after flush.
                # Use the end of framing as the shared boundary in additive paths.
                early += int(arrival < flushed)
                path = dict(
                    action_to_commit=commit - begin, commit_to_window=built - commit,
                    delta_build=encoded - built, fanout=ready - encoded,
                    session_lookup=record - ready, session_active=actor - record,
                    route_check=auth - actor, sink_ready=send - auth, deflate=b - a,
                    framing_other=framed - send - (b - a),
                    frame_to_string=arrival - framed, client=applied - arrival)
                check(sum(path.values()) == applied - begin, 'path does not balance')
                paths.append((applied - begin, i, path))
                group = by_size[size]
                for k, v in dict(applied=applied - begin, frame_to_string=arrival - framed,
                                 delta_to_flush=flushed - encoded, auth=auth - ready,
                                 callback_to_apply=applied - arrival).items():
                    group[k].append(v)
                for k, v in dict(
                        **path, auth=auth - ready, account_wait=first + second,
                        session_account=first, route_account=second, flush=flushed - framed,
                        delta_to_flush=flushed - encoded, feed_lock=locked - entry,
                        flush_to_string=arrival - flushed).items():
                    details[k].append(v)
        if traced and i >= 2:
            details['delta_to_first_flush'].append(min(flushes) - encoded)
            details['delta_to_last_flush'].append(max(flushes) - encoded)
            details['flush_spread'].append(max(flushes) - min(flushes))
    check(len(totals) == 20000 and not frames, 'incomplete delivery')
    result = dict(groups=sizes, observations=len(totals), applied_ms=stats(totals))
    if traced:
        elapsed, i, path = sorted(paths, key=lambda r: r[0])[18999]
        check(elapsed / 1000 == result['applied_ms'][1], 'p95 mismatch')
        # 400 observations ranked from 94% (exclusive) through 96% (inclusive).
        cohort = sorted(paths, key=lambda r: r[0])[18800:19200]
        near = {k: round(sum(r[2][k] for r in cohort) / len(cohort) / 1000, 5)
                for k in path}
        result.update(
            mean_near_p95_ms=near,
            starts_near_p95=sum(i % 2 == 0 for _, i, _ in cohort),
            action_at_p95='cancel' if i % 2 else 'start',
            path_at_p95_ms={k: v / 1000 for k, v in path.items()},
            account_calls_per_send=dict(checks), received_before_flush_return=early,
            spans_ms={k: stats(v) for k, v in details.items()},
            by_process_size_ms={n: {k: stats(v) for k, v in group.items()}
                                for n, group in by_size.items()})
    return result


if __name__ == '__main__':
    print(json.dumps([profile(Path(arg)) for arg in sys.argv[1:]], indent=2))
