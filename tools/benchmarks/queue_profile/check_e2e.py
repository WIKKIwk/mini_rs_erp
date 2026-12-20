"""Replay a completed 1,000-peer wave and test rejection of trace corruption."""

import json
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main, skipUnless

from e2e import profile, quantiles


wave = Path(sys.argv.pop(1)).resolve() if __name__ == "__main__" else None


@skipUnless(wave, "pass the traced directory to check_e2e.py")
class TraceTest(TestCase):
    def test_population(self):
        report = profile(wave)
        self.assertEqual(report["observations"], 20000)
        spans = report["at_p95"].copy()
        total = spans.pop("total")
        self.assertAlmostEqual(total, sum(spans.values()))
        self.assertEqual(total, report["all"][1])
        self.assertEqual(quantiles(range(1000, 21000, 1000)), [10.5, 19, 20])

    def corrupt(self, name, replace, message):
        with TemporaryDirectory() as tmp:
            clone = Path(tmp)
            for p in wave.iterdir():
                if p.name != name:
                    (clone / p.name).symlink_to(p)
            (clone / name).write_text(replace((wave / name).read_text()))
            with self.assertRaisesRegex(ValueError, message):
                profile(clone)

    def test_duplicate_peer(self):
        def duplicate(raw):
            rows = json.loads(raw)
            rows[0][4] = rows[1][4]
            return json.dumps(rows)

        self.corrupt("fan1_2", duplicate, "peer mismatch")

    def test_missing_server_delivery(self):
        self.corrupt("marks", lambda s: s.replace("qps ", "skipped ", 1),
                     "missing server delivery")

    def test_out_of_order(self):
        def negative(raw):
            row = json.loads(raw)
            row[6] = row[7] + 1
            return json.dumps(row)

        self.corrupt("ui2", negative, "client clocks")

    def test_wrong_revision(self):
        def stale(raw):
            row = json.loads(raw)
            row[3] -= 1
            return json.dumps(row)

        self.corrupt("ui3", stale, "revision gap")


if __name__ == "__main__":
    main()
