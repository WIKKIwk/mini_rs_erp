"""Validate one traced sequence window per action and summarize elapsed time."""
from collections import defaultdict
import json
from pathlib import Path
from statistics import mean
import sys

import e2e


# Adjacent boundaries partition commit to ready. Timings of nested and
# concurrently polled operations are reported separately.
PATH = """commit invalidate building request lock locked rebuild queues candidates
candidate_maps canonical candidate_routes candidate_orders scope_ids competitors
peer_maps inputs stage_controls configuration routes route_index visible filtered
sequences holds versions controls rules stage_rules settings stations_index details
peers parallel read_done index_done stage_work stations stations_done joined
copy_output stage_states queue_states statuses remaining frozen released programs
trim complete returned published scoped training customers selection numbers
payload page built""".split()
BLOCKS = {
    'commit_to_signal': 'commit invalidate',
    'wake_and_page_setup': 'invalidate rebuild',
    'initial_queue_reads': 'rebuild candidates',
    'first_map_read': 'candidates candidate_maps',
    'scope_discovery': 'candidate_maps competitors',
    'second_map_read': 'competitors peer_maps',
    'stage_and_station_config': 'peer_maps configuration',
    'projection_and_sequences': 'configuration controls',
    'control_setup': 'controls parallel',
    'parallel_store_reads': 'parallel read_done',
    'work_and_indexing': 'read_done stations',
    'station_loop': 'stations stations_done',
    'control_return_and_join': 'stations_done joined',
    'output_map_copy': 'joined copy_output',
    'stage_queue_and_visibility': 'copy_output released',
    'compiled_maps': 'released programs',
    'scope_trim_and_sort': 'programs complete',
    'return_cleanup': 'complete returned',
    'publish': 'returned scoped',
    'page_and_window': 'scoped built',
}
MAP = 'map_acquire map_connect map_begin map_index map_lookup map_commit map_order map_copy'.split()
STATION = 'station order_lists reentry gates common plan reduce save'.split()


def validate(ok, message):
    if not ok:
        raise ValueError(message)


def differences(stamps, names):
    points = [stamps[key] for key in names]
    validate(e2e.ordered(points), 'timestamp order: ' + ' '.join(names))
    return {b: stamps[b] - stamps[a] for a, b in zip(names, names[1:])}


def breakdown(trace, commit, signal):
    marks = defaultdict(list)
    for name, at in trace['events']:
        marks[name].append(at)
    counts = trace['counts']
    stamps = dict(commit=commit, invalidate=signal)
    for name in PATH[2:]:
        validate(len(marks[name]) == 1, 'missing or repeated ' + name)
        stamps[name] = marks[name][0]
    intervals = differences(stamps, PATH)
    blocks = {}
    previous = 'commit'
    for name, pair in BLOCKS.items():
        start, end = pair.split()
        validate(start == previous, 'gap in partition')
        blocks[name] = stamps[end] - stamps[start]
        previous = end
    total = stamps['built'] - commit
    validate(sum(blocks.values()) == total == sum(intervals.values()), 'unbalanced window')
    nested = {}
    for start, finish, branches in [
        ('rebuild', 'queues', 'queue_read order_read'),
        ('controls', 'joined', 'logs lifecycles'),
        ('parallel', 'read_done', 'materials sessions batches opening preflight downtimes reservations'),
    ]:
        for branch in branches.split():
            validate(len(marks[branch]) == 1, 'missing or repeated ' + branch)
            point = marks[branch][0]
            validate(stamps[start] <= point <= stamps[finish], 'branch outside join')
            nested[branch] = point - stamps[start]

    for keys, n, prefix, bounds in [
        (MAP, 2, 'maps', [('candidates', 'candidate_maps'), ('competitors', 'peer_maps')]),
        (STATION, counts['stations'], 'stations', [('stations', 'stations_done')] * counts['stations']),
    ]:
        validate(n > 0 and all(len(marks[k]) == n for k in keys), 'bad ' + prefix + ' count')
        previous = 0
        for i, (start, end) in enumerate(bounds):
            row = {k: marks[k][i] for k in keys}
            validate(max(previous, stamps[start]) <= row[keys[0]] <= row[keys[-1]] <= stamps[end],
                     'overlapping ' + prefix)
            previous = row[keys[-1]]
            for label, span in differences(row, keys).items():
                key = prefix + '_' + label
                nested[key] = nested.get(key, 0) + span
    validate(counts['map_keys'] == counts['maps'] + counts['candidates'], 'map index cardinality')
    validate(counts['output_orders'] == counts['scope_orders'] == counts['detail_orders'],
             'wrong output scope')
    for keys in [('program_hit', 'program_compile'), ('stage_hit', 'stage_miss', 'stage_bypass')]:
        validate(sum(counts.get(k, 0) for k in keys) == counts['output_orders'], 'cache accounting')
    counters, detail = split_detail(counts)
    return dict(window=total, snapshot=stamps['returned'] - stamps['rebuild'],
                blocks=blocks, steps=intervals, nested=nested, counts=counters, detail=detail)


def split_detail(counts):
    # The optional detail probe records sums of elapsed nanoseconds per
    # window. Convert once to the microseconds used by the outer timestamps.
    timers = {k[3:]: v / 1000 for k, v in counts.items() if k.startswith('ns_')}
    if timers:
        reasons = ('no_candidate', 'uncacheable', 'only_station_gates', 'other_changes')
        validate(sum(counts.get(k, 0) for k in reasons) == counts['pending'],
                 'unclassified control cache miss')
        outcomes = ('new_result', 'same_result', 'changed_result')
        validate(sum(counts.get(k, 0) for k in outcomes) <= counts['reduce_calls'],
                 'too many materialized controls')
        validate(counts.get('actions_differ', 0) <= counts.get('changed_result', 0)
                 and counts.get('reason_differs', 0) <= counts.get('changed_result', 0),
                 'inconsistent control comparison')
    return {k: v for k, v in counts.items() if not k.startswith('ns_')}, timers


def summarize(rows):
    def stats(values):
        return [round(mean(values) / 1000, 5), *e2e.quantiles(values)]

    result = {key: stats([r[key] for r in rows]) for key in ['window', 'snapshot']}
    for group in ('blocks', 'steps', 'nested', 'counts', 'detail'):
        columns = sorted({k for row in rows for k in row[group]})
        values = {k: [r[group].get(k, 0) for r in rows] for k in columns}
        if not columns:
            continue
        if group == 'counts':
            result[group] = {k: [min(v), round(mean(v), 2), max(v)] for k, v in values.items()}
        else:
            result[group] = {k: stats(v) for k, v in values.items()}
    return result


def profile(folder):
    def read(key):
        return json.loads((folder / key).read_text())

    client = e2e.profile(folder)
    validate((folder / 'bytes').read_text().strip() == 'skip', 'byte counting')
    validate(all(not read(p.name) for p in folder.glob('peers[0-3]')), 'unexpected peer tracing')
    sql = read('map_sql')
    result = dict(applied=client['all'], observations=client['observations'],
                  map_sql={k: [v[0], round(v[1], 4), v[2]] for k, v in sql.items()})
    markers = (folder / 'markers').read_text().splitlines()
    if not markers:
        return result
    signals, traces = {}, defaultdict(list)
    for line in markers:
        label, number, payload = line.split(' ', 2)
        validate(label == 'qp', 'wrong probe')
        if payload.startswith('invalidate '):
            revision = int(payload.split()[1])
            validate(revision not in signals, 'duplicate invalidation')
            signals[revision] = int(number)
        else:
            traces[int(number)].append(json.loads(payload))
    commits = read('results')['commits']
    records = []
    for i, commit in enumerate(commits):
        ui = read(f'ui{i}')
        revision = ui[3]
        candidates = traces[revision]
        validate(len(candidates) == 1 and revision in signals, 'revision match')
        data = breakdown(candidates[0], commit, signals[revision])
        validate(commit + data['window'] <= ui[6], 'window after delivery')
        if i >= 2:
            records.append(data)
    validate(len(records) == 20, 'wrong sample size')
    result['trace'] = summarize(records)
    for name, subset in [('start', records[::2]), ('cancel', records[1::2])]:
        summary = summarize(subset)
        result[name] = {k: summary[k] for k in ('window', 'snapshot', 'blocks', 'counts')}
    return result


if __name__ == '__main__':
    print(json.dumps([profile(Path(arg)) for arg in sys.argv[1:]], indent=2))
