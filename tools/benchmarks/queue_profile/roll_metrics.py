"""Validate both subscribed windows against each commit before reporting."""
import json
import math
from pathlib import Path
import statistics
import sys


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def stats(values):
    ordered = sorted(values)
    return dict(median=round(statistics.median(ordered)/1000, 3),
                p95=round(ordered[math.ceil(.95*len(ordered))-1]/1000, 3),
                maximum=round(ordered[-1]/1000, 3))


def sizes(fan):
    groups = fan if isinstance(fan, list) else [fan]*3
    check(len(groups) == 3 and all(type(n) is int and n > 0 for n in groups), 'invalid group sizes')
    return groups


def collect(path, fan):
    def get(key):
        return json.loads((path / key).read_text())

    steps = get('config')['steps']
    results = get('results')
    check('All tests passed' in (path/'flutter.log').read_text() and
          not (path/'abort').exists() and (path/'done').exists(), 'incomplete run')
    check(len(steps) == len(results['commits']) == 41, 'write count')
    check(get('count') == fan and min(results['sockets']) >= sum(sizes(fan))+1, 'subscriber count')
    prev = 0
    last = None
    metrics = {}
    deltas = 0
    double_steps = 0
    tail = None
    samples = results['samples']
    check(len(samples) == len(steps)+1, 'resources')
    for i, step in enumerate(steps):
        station = step['station']
        start, ack = get(f'http{i}')
        commit = results['commits'][i]
        check(prev <= start <= commit <= ack, 'overlap or bad commit clock')
        ui = get(f'ui{i}')
        rev = ui[1]
        # Temporary pause also invalidates the service directly. A single
        # committed action may advance the live counter twice.
        if last is not None and rev == last+2 and step['name'] == 'temporary_pause':
            double_steps += 1
        else:
            check(last is None or rev == last+1, 'unexpected revision')
        last = rev
        clients = [ui[:6]]
        for group in (1, 2, 3):
            rows = get(f'fan{group}_{i}')
            check(sorted(r[0] for r in rows) == list(range(sizes(fan)[group-1])), 'lost or duplicate subscriber')
            clients.extend(rows)
        check(all(len(r)==6 and r[1]==rev and min(r[2:4])>=commit and r[4:]==ui[4:6]
                  for r in clients), 'broken delivery')
        check(ui[6]>=max(ui[2:4]), 'widget timing')
        check(step['name']=='qr_merge' or ui[4+station]==1, 'missing state delta')
        deltas += sum(sum(r[4:]) for r in clients)
        prev_end = max(ack, ui[6], max(max(r[2:4]) for r in clients))
        group = metrics.setdefault(step['name'], dict(http=[], commit=[], apply=[], both=[],
                                                      widget=[], sql=[], sql_ms=[], delta=0))
        if step['scan']:
            begin, finish = get(f'scan{i}')
            check(prev <= begin < finish <= start, 'QR preview timing')
            group.setdefault('lookup', []).append(finish-begin)
        group['http'].append(ack-start)
        group['commit'].append(commit-start)
        group['apply'].extend(r[2+station]-start for r in clients)
        group['both'].extend(max(r[2:4])-start for r in clients)
        group['widget'].append(ui[6]-start)
        group['sql'].append(samples[i+1][0]-samples[i][0])
        group['sql_ms'].append(samples[i+1][1]-samples[i][1])
        group['delta'] += ui[4+station]
        slowest = max(r[2+station] for r in clients)-start
        if tail is None or slowest > tail['apply_us']:
            tail = dict(write=i+1, action=step['name'], commit_us=commit-start,
                        http_us=ack-start, admin_apply_us=ui[2+station]-start,
                        apply_us=slowest, both_us=max(max(r[2:4]) for r in clients)-start)
        prev = prev_end
    frames = len(steps)*(sum(sizes(fan))+1)*2
    return metrics, dict(slowest=tail, sockets=results['sockets'], frames=frames, deltas=deltas, double_steps=double_steps,
                         checkpoints=frames-deltas, sql_calls=samples[-1][0]-samples[0][0],
                         sql_ms=round(samples[-1][1]-samples[0][1], 3),
                         cpu_seconds=round(samples[-1][2]-samples[0][2], 3),
                         rss_mib=[round(n/1048576, 2) for n in
                                  (samples[0][3], max(r[3] for r in samples), samples[-1][3])])


def report(paths, fan=333):
    totals, waves = {}, []
    for path in paths:
        metrics, wave = collect(path, fan)
        waves.append(wave)
        for name, group in metrics.items():
            target = totals.setdefault(name, {})
            for key, data in group.items():
                if key=='delta':
                    target[key] = target.get(key, 0)+data
                else:
                    target.setdefault(key, []).extend(data)
    output = {}
    for name, group in totals.items():
        output[name] = dict(writes=len(group['http']), delta_writes=group['delta'],
                            sql_per_write=round(statistics.mean(group['sql']), 2),
                            sql_ms_per_write=round(statistics.mean(group['sql_ms']), 3),
                            **{k:stats(v) for k,v in group.items() if k not in ('delta','sql','sql_ms')})
    return dict(subscribers=sum(sizes(fan))+1,waves=waves,actions=output,
                apply=stats([x for g in totals.values() for x in g['apply']]),
                both=stats([x for g in totals.values() for x in g['both']]),
                lookup=stats([x for g in totals.values() for x in g.get('lookup',[])]))


if __name__=='__main__':
    print(json.dumps(report([Path(name) for name in sys.argv[1:]]),indent=2))
