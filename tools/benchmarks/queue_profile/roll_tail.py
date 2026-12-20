"""Aggregate the 33rd roll write without exporting traces or identities."""
import json
from pathlib import Path
import sys

from roll_metrics import check, sizes, stats
from roll_profile import millis, profile


def coverage(start, end, spans):
    """Time covered by the union of clipped intervals, in microseconds."""
    check(start <= end, 'negative wait')
    cursor = start
    total = 0
    for a, b in sorted(spans):
        check(a <= b, 'negative span')
        total += max(0, min(end, b) - max(cursor, a))
        cursor = max(cursor, b)
    return millis(total)


def samples(cpu, start, end):
    count = types = stubs = 0
    for ts, tag, stack in cpu['samples']:
        if start <= ts + cpu['offset'] <= end:
            count += 1
            if tag == 'DRT_TypeCheck':
                types += 1
                stubs += any('TypeTestingStubGenerator' in cpu['functions'][k] for k in stack)
    return dict(samples=count, type_check=types, stub_generator=stubs,
                offset_difference_us=cpu['offset']-cpu['endOffset'])


def stream_spans(rows, reads):
    stamps = {(peer, i, j): times for peer, i, j, *times in reads}
    check(len(stamps) == len(rows) == len(reads), 'missing or duplicate iterator stamps')
    spans = {}
    for row in rows:
        a, b, *pull = stamps.pop(tuple(row[1:4]))
        check(row[7] <= a <= b <= row[8], 'iterator read timing')
        if row[8]-row[7] <= 1000:
            continue
        durations = spans.setdefault(row[2]+1, dict(event=[], current=[], next_call=[]))
        durations['event'].append(row[8]-row[7])
        durations['current'].append(b-a)
        if pull:
            added, returned = pull
            check(b <= added <= returned <= row[8], 'iterator pull timing')
            durations['next_call'].append(returned-added)
    return {i: {k: dict(sum_ms=millis(sum(v)), **stats(v)) for k, v in parts.items() if v}
            for i, parts in spans.items() if len(parts['event']) >= 10}


def tail(d):
    def get(name):
        return json.loads((d/name).read_text())

    count = get('count')
    run = profile(d, count)
    check(sum(sizes(count)) == 999, 'expected 1000 subscribers')
    w = run['writes'][32]
    check(w['name'] == 'resume_roll', 'wrong action')
    first, second = w['windows']
    last = first['slowest']
    start = get('http32')[0]
    groups = []
    for g in (1, 2, 3):
        data = get(f'trace{g}')
        rows = [r for r in data if r[2] == 32]
        slow = [r for r in rows if r[8]-r[7] > 1000]
        peaks = {}
        for r in data:
            if r[8]-r[7] > 1000:
                peaks[r[2]+1] = peaks.get(r[2]+1, 0)+1
        metrics = first['clients'][g]
        item = dict(first_max=metrics['apply']['maximum'], tick_gap=metrics['max_tick_gap'],
                    over_1ms=len(slow), distinct=len({r[1] for r in slow}),
                    spikes={i: n for i, n in peaks.items() if n >= 10})
        if slow:
            item['slow_ms'] = stats(r[8]-r[7] for r in slow)
        if (d/f'cpu{g}').exists():
            item['vm'] = samples(get(f'cpu{g}'), start, max(r[9] for r in rows))
        if (d/f'reads{g}').exists():
            item['spike_detail'] = stream_spans(data, get(f'reads{g}'))
        if g == last['group']:
            recipient = max((r for r in rows if r[3] == 0), key=lambda r: r[9])
            check(millis(recipient[9]-start) == last['total'], 'wrong tail')
            end = recipient[5]
            begin = end-round(last['path']['string']*1000)
            for name, source in [('slow', slow), ('all', rows)]:
                item[name+'_other_peer_overlap'] = coverage(
                    begin, end, ((r[7], r[8]) for r in source if r[1] != recipient[1]))
        groups.append(item)
    return dict(groups=sizes(count), frames=run['wave']['frames'], http=w['http'],
                admin=first['clients'][0]['apply']['maximum'], first=first['total'],
                last_flush=[win['flush_at']['maximum'] for win in (first, second)],
                both=max(win['total']['maximum'] for win in (first, second)),
                slowest=last, fan=groups)


if __name__ == '__main__':
    print(json.dumps({Path(d).name: tail(Path(d)) for d in sys.argv[1:]}, indent=2))
