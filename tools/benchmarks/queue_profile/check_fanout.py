import json
from pathlib import Path
import tempfile
import unittest

from fanout import markers, profile, stats


class FanoutTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.log = self.folder / 'markers'

    def test_nearest_rank(self):
        self.assertEqual(stats(range(1, 21)), [.0105, .019, .02])

    def test_distinguish_revisions_and_peers(self):
        keys = [(1, 1), (1, 2), (2, 1)]
        self.log.write_text('qp 7 encoded 2\n' + ''.join(
            'qps ' + json.dumps([r, p] + [0] * 15) + '\n' for r, p in keys))
        frames, stages = markers(self.folder)
        self.assertEqual(sorted(frames), keys)
        self.assertEqual(stages['encoded'], [(7, 2)])
        self.log.write_text(self.log.read_text() * 2)
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            markers(self.folder)

    def test_incomplete_send(self):
        self.log.write_text('qps [2, 1, 0]\n')
        with self.assertRaisesRegex(ValueError, 'invalid send'):
            markers(self.folder)

    def test_unfinished_wave(self):
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            profile(self.folder)


if __name__ == '__main__':
    unittest.main()
