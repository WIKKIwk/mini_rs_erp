import unittest

from snapshot import MAP, PATH, STATION, breakdown, split_detail


def sample():
    clock = {key: index * 100 for index, key in enumerate(PATH)}
    markers = [(k, v) for k, v in clock.items() if k not in ('commit', 'invalidate')]
    for start, keys in [('candidates', MAP), ('competitors', MAP), ('stations', STATION)]:
        markers.extend((name, clock[start] + 5 * i) for i, name in enumerate(keys, 1))
    for start, names in [('rebuild', 'queue_read order_read'), ('controls', 'logs lifecycles'),
                         ('parallel', 'materials sessions batches opening preflight downtimes reservations')]:
        markers.extend((k, clock[start] + 90) for k in names.split())
    counts = dict(stations=1, maps=2, candidates=1, map_keys=3, scope_orders=1,
                  output_orders=1, detail_orders=1, program_hit=1, stage_hit=1)
    return dict(events=sorted(markers, key=lambda row: row[1]), counts=counts)


class SnapshotTest(unittest.TestCase):
    def test_parallel_reads_overlap_and_map_passes_are_serial(self):
        result = breakdown(sample(), 0, 100)
        self.assertEqual(result['nested']['maps_map_copy'], 10)
        self.assertEqual(result['nested']['materials'], 90)
        self.assertEqual(result['blocks']['parallel_store_reads'], 100)
        self.assertEqual(sum(result['blocks'].values()), (len(PATH) - 1) * 100)

    def test_invalid_traces_are_rejected(self):
        missing = sample()
        missing['events'] = [row for row in missing['events'] if row[0] != 'map_copy']
        duplicate = sample()
        duplicate['events'].append(('built', 9000))
        mismatch = sample()
        mismatch['counts']['stage_hit'] = 0
        overrun = sample()
        overrun['events'] = [(k, 100000 if k == 'batches' else t) for k, t in overrun['events']]
        for trace in [missing, duplicate, mismatch, overrun]:
            with self.subTest(), self.assertRaises(ValueError):
                breakdown(trace, 0, 100)

    def test_detail_reasons_partition_misses_and_timers_use_microseconds(self):
        row = dict(pending=3, only_station_gates=2, other_changes=1, reduce_calls=3,
                   changed_result=1, reason_differs=1, same_result=2, ns_work=1750)
        counts, detail = split_detail(row)
        self.assertEqual(detail, {'work': 1.75})
        self.assertNotIn('ns_work', counts)
        for key in ('pending', 'same_result', 'reason_differs'):
            with self.subTest(key=key), self.assertRaises(ValueError):
                split_detail({**row, key: row[key] + 1})

    def test_two_stations_cannot_overlap(self):
        trace = sample()
        trace['counts']['stations'] += 1
        trace['events'].extend([r for r in trace['events'] if r[0] in STATION])
        with self.assertRaisesRegex(ValueError, 'overlapping stations'):
            breakdown(trace, 0, 100)


if __name__ == '__main__':
    unittest.main()
