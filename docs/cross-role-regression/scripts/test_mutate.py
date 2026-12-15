"""Runner safety and classification checks. These are not business test results."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import time
import unittest
from unittest.mock import patch

import mutate


def result(fail=False):
    return dict(old=dict(passed=['legacy'], failed=[], detail=''),
                new=dict(passed=[] if fail else ['ownership'],
                         failed=['ownership'] if fail else [],
                         detail='wrong role' if fail else ''))


class MutationSafetyTest(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        directory = Path(temp.name)
        self.work = directory / 'copy'
        self.root = directory / 'source'
        self.out = directory / 'results'
        self.item = dict(id='S00', path='example.rs', find='yes', replace='no', failure='wrong role')
        self.spec = dict(repo='ERP', changes=[self.item])
        self.src = self.root / self.item['path']
        self.copy = self.work / self.item['path']
        for f in self.src, self.copy:
            f.parent.mkdir()
            f.write_text('yes')

    def run_cases(self, *cases):
        def sequence():
            for index, case in enumerate(cases):
                self.assertEqual(self.src.read_text(), 'yes')
                if self.copy.exists():
                    self.assertEqual(self.copy.read_text(), 'no' if index == 1 else 'yes')
                yield case
        with patch.object(mutate, 'rust_run', side_effect=sequence()):
            mutate.campaign(self.root, self.work, self.spec, self.out, 1)

    def test_legacy_pass_new_assertion_and_restoration(self):
        self.run_cases(result(), result(True), result())
        data = json.loads((self.out / 'S00.json').read_text())
        self.assertEqual((data['old'], data['new']), ('SURVIVED','KILLED'))
        self.assertEqual(self.src.read_bytes(), self.copy.read_bytes())

    def test_restores_on_runner_error(self):
        with self.assertRaisesRegex(OSError,'interrupted'):
            self.run_cases(result(), OSError('interrupted'))
        self.assertEqual(self.src.read_bytes(), self.copy.read_bytes())

    def test_rejects_link_to_actual_file(self):
        self.copy.unlink()
        self.copy.symlink_to(self.src)
        with self.assertRaisesRegex(RuntimeError,'Unsafe'):
            self.run_cases(result())
        self.assertEqual(self.src.read_text(), 'yes')

    def test_refuses_source_checkout(self):
        with self.assertRaisesRegex(ValueError,'separate'):
            mutate.campaign(self.root,self.root,self.spec,self.out,1)

    def test_rejects_empty_baseline(self):
        empty = result()
        empty['old']['passed'] = []
        with self.assertRaisesRegex(RuntimeError,'Baseline'):
            self.run_cases(empty)

    def test_rejects_broken_restoration(self):
        with self.assertRaisesRegex(RuntimeError,'Restored'):
            self.run_cases(result(),result(True),result(True))

    def test_unrelated_failure_is_invalid(self):
        unrelated = result(True)
        unrelated['new']['detail'] = 'missing order'
        self.run_cases(result(),unrelated,result())
        self.assertEqual(json.loads((self.out/'S00.json').read_text())['new'],'INVALID')

    def test_infrastructure_failures_are_not_kills(self):
        self.out.mkdir()
        for error in ('COMPILE_ERROR','TIMEOUT','INVALID'):
            mutate.record(self.item,1,'hash',time.monotonic(),{'error':error},result(),self.out)
            data = json.loads((self.out/'S00.json').read_text())
            self.assertEqual((data['old'],data['new']),(error,error))


if __name__ == '__main__':
    unittest.main()
