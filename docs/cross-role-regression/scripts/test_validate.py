"""Exercise validator failures using tiny isolated ledgers, never the audit files."""
import csv
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import validate


class TraceabilityTest(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.erp = Path(work.name).resolve()
        self.base = self.erp / 'docs' / 'regression'
        for directory in [self.base, self.base.parent / 'cross-role-matrix', self.erp / 'tests']:
            directory.mkdir(parents=True)
        self.test = self.erp / 'tests' / 'cut.rs'
        self.test.write_text('#[test]\nfn cut_works() {}\n')
        for attribute, value in [('BASE', self.base), ('ROOTS', {'ERP': self.erp})]:
            patch = mock.patch.object(validate, attribute, value)
            patch.start()
            self.addCleanup(patch.stop)
        self.addCleanup(validate.content.cache_clear)
        self.sid = 'CR-REPAUSE-004'
        before = dict(scenario_id=self.sid, expected_business='ALLOWED')
        self.put('../cross-role-matrix/matrix.csv', [before])
        self.put('coverage-before.csv', [before])
        self.put('coverage-after.csv', [dict(
            **before, coverage_before='NOT_COVERED', coverage_after='COVERED',
            validation='SUPPORTED', runtime_status='VERIFIED', pg_runtime='NOT_EXECUTED')])
        self.link = dict(
            scenario_id=self.sid, repository='ERP', test_file='tests/cut.rs',
            test_function='cut_works', variant='', origin='NEW', layer='SERVICE',
            match='DIRECT', assertions='actor and token', suite='Cut',
            executed_test='cut_works', runtime_status='PASSED', verified='YES', mutation_ids='')
        self.put('scenario-test-map.csv', [self.link])
        self.put('test-execution.csv', [dict(repo='ERP', suite='Cut', test='cut_works', status='PASSED')])
        self.put('mutation-results.csv', [dict(id='R01', after='NOT_EXECUTED')])

    def put(self, name, entries):
        with (self.base / name).open('w') as f:
            writer = csv.DictWriter(f, entries[0].keys())
            writer.writeheader()
            writer.writerows(entries)

    def expect_error(self, message):
        self.assertTrue(any(message in e for e in validate.validate()), message)

    def test_direct_evidence(self):
        self.assertEqual(validate.validate(), [])

    def test_unknown_id(self):
        self.put('scenario-test-map.csv', [dict(self.link, scenario_id='CR-INVALID-900')])
        self.expect_error('unknown scenario')

    def test_duplicate(self):
        self.put('scenario-test-map.csv', [self.link, self.link])
        self.expect_error('duplicate mapping')

    def test_missing_source(self):
        self.test.unlink()
        self.expect_error('missing or invalid source')

    def test_plain_helper_cannot_claim_coverage(self):
        self.test.write_text('fn cut_works() {}\n')
        self.expect_error('no such test')

    def test_unrelated_execution_target(self):
        self.put('scenario-test-map.csv', [dict(self.link,execution_target='tests/other.rs')])
        self.expect_error('wrong execution target')

    def test_renamed_function(self):
        self.test.write_text('#[test]\nfn other_case() {}\n')
        self.expect_error('no such test')

    def test_coverage_without_assertions(self):
        self.put('scenario-test-map.csv', [dict(self.link, match='NEARBY')])
        self.expect_error('marked covered without a direct test')

    def test_not_executed_cannot_be_verified(self):
        self.put('scenario-test-map.csv', [dict(self.link, runtime_status='NOT_EXECUTED')])
        self.expect_error('false VERIFIED')

    def test_passing_test_requires_execution_record(self):
        self.put('test-execution.csv', [dict(repo='ERP', suite='Cut', test='other', status='PASSED')])
        self.expect_error('missing PASSED run')


    def test_unmapped_new_case(self):
        self.put('test-execution.csv', [
            dict(repo='ERP', suite='Cut', test=name, status='PASSED', stage='NEW')
            for name in ('cut_works','unlinked')])
        self.expect_error('Unmapped new test')

    def test_no_business_inference(self):
        before = dict(scenario_id=self.sid, expected_business='UNKNOWN')
        self.put('../cross-role-matrix/matrix.csv', [before])
        self.put('coverage-before.csv', [before])
        self.expect_error('expected business changed')


if __name__ == '__main__':
    unittest.main()
