"""Path arithmetic and identity checks for roll profiling."""
import unittest

from roll_profile import intervals, unique
from roll_tail import coverage, samples, stream_spans


class TestIntervals(unittest.TestCase):
    def setUp(self):
        self.marks = {(7, 'building0'): 5, (7, 'built0'): 8, (7, 'encoded0'): 9}
        self.send = [7, 41, 4, 6, 9, 10, 13, 20, 2, 4, 2, 24, 25, 26, 29, 30, 34, 0, 1024]
        self.receive = [1, 41, 32, 0, 7, 32, 33, 34, 35, 36]

    def sample(self):
        return intervals(1, 3, self.marks, self.send, self.receive)

    def test_flush_and_feed_wait_overlap_the_path(self):
        s = self.sample()
        self.assertEqual(s['total'], 35)
        self.assertEqual(sum(s['path'].values()), 35)
        self.assertEqual(s['flush'], 4)
        self.assertEqual(s['path']['string'], 2)
        self.assertEqual(s['post_string'], 4)
        self.assertEqual(s['account_wait'], 6)

    def test_uncompressed_message(self):
        self.send[13:15] = [0, 0]
        self.assertEqual(self.sample()['deflate'], 0)

    def test_other_subscribers_cannot_double_count_the_same_time(self):
        self.assertEqual(coverage(10, 30, [(26, 50), (8, 14), (12, 20), (4, 6)]), 0.014)
        self.assertEqual(coverage(10, 30, []), 0)
        with self.assertRaises(ValueError):
            coverage(10, 30, [(17, 16)])

    def test_vm_window_uses_offset(self):
        cpu = dict(offset=10, endOffset=9, functions=['TypeTestingStubGenerator'],
                   samples=[[9, 'DRT_TypeCheck', [0]], [11, 'Dart', []], [12, 'DRT_TypeCheck', [0]]])
        self.assertEqual(samples(cpu, 20, 22), dict(samples=2, type_check=1,
                                                  stub_generator=1, offset_difference_us=1))

    def test_next_pull_ends_before_delivery(self):
        rows = [[i, i, 9, 0, 10, 0, 1, 2, 1300, 1500] for i in range(10)]
        reads = [[i, 9, 0, 3, 7, 10, 1210] for i in range(10)]
        self.assertEqual(stream_spans(rows, reads)[10]['next_call']['sum_ms'], 12)
        reads[-1][-1] = 1400
        with self.assertRaises(ValueError):
            stream_spans(rows, reads)

    def test_invalid_paths(self):
        for key, value in [(1, 58), (3, 1), (4, 8), (5, 29), (8, 39)]:
            with self.subTest(field=key), self.assertRaises(ValueError):
                self.receive[key] = value
                try:
                    self.sample()
                finally:
                    self.setUp()
        with self.assertRaises(ValueError):
            unique(self.marks, (7, 'built0'), 12)


if __name__ == '__main__':
    unittest.main()
