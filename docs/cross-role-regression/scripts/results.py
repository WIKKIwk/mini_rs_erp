#!/usr/bin/env python3
"""Recount the requested inventory, including unresolved decisions and unrun tests."""
from collections import Counter, defaultdict

from metrics import read, write


def count_tests(rows):
    # A second execution of the same named case is a retry, not more coverage.
    final = {}
    for row in rows:
        key = row['repo'], row['target'], row['test']
        if key not in final or row['status'] != 'NOT_EXECUTED':
            final[key] = row['status']
    counts = Counter(final.values())
    return dict(total=len(final), executed=counts['PASSED'] + counts['FAILED'],
                passed=counts['PASSED'], failed=counts['FAILED'], ignored=counts['IGNORED'],
                not_executed=counts['NOT_EXECUTED'])


def results():
    rows = read('coverage-after.csv')
    links = read('scenario-test-map.csv')
    tests = read('test-execution.csv')
    assignments = read('scenarios/priorities.csv')
    validations = read('scenarios/validation.csv')
    changed = {r['scenario_id']: r for r in rows if r['selected'] == 'YES'}
    review = {r['scenario_id']: r for r in validations}
    assert len(changed) == len(assignments) == len(validations) == 938
    assert set(review) == set(changed) == {r['scenario_id'] for r in assignments}
    groups = defaultdict(set)
    for entry in assignments:
        key = entry['scenario_id']
        assert entry['priority'] == changed[key]['priority']
        assert entry['operation_id'] == changed[key]['operation_id']
        assert entry['before'] == changed[key]['coverage_before']
        assert review[key]['validation'] == changed[key]['validation']
        groups[entry['module']].add(key)
        groups[entry['priority']].add(key)
    assert len(groups['P0']) == 658 and len(groups['P1']) == 280
    groups['TARGET'] = set(changed)
    summaries = []
    for module, ids in sorted(groups.items()):
        decisions = Counter(changed[k]['validation'] for k in ids)
        statuses = Counter(changed[k]['status'] for k in ids)
        direct = {r['scenario_id'] for r in links if r['scenario_id'] in ids
                  and r['origin'] == 'NEW' and r['verified'] == 'YES' and r['match'] == 'DIRECT'}
        assert all(changed[k]['validation'] == 'SUPPORTED' for k in direct)
        for repo in ('ERP', 'V2'):
            covered = {r['scenario_id'] for r in links if r['scenario_id'] in ids
                       and r['origin'] == 'NEW' and r['verified'] == 'YES' and r['repository'] == repo}
            decisions[repo] = len(covered)
        summaries.append(dict(
            group=module, selected=len(ids), reviewed=len(ids) - decisions['PENDING'],
            supported=decisions['SUPPORTED'], decisions=decisions['BUSINESS_DECISION_REQUIRED'],
            conflict=decisions['CONFLICT'], pending=decisions['PENDING'],
            blocked=decisions['BLOCKED'], defect=decisions['CONFIRMED_DEFECT'],
            covered=statuses['COVERED'], partial=statuses['PARTIALLY_COVERED'],
            uncovered=statuses['NOT_COVERED'], unrun=statuses['NOT_EXECUTED'],
            new_direct_pass=len(direct), erp_any_pass=decisions['ERP'], v2_any_pass=decisions['V2'],
            pg_direct_pass=sum(changed[k]['pg_runtime'] == 'VERIFIED' for k in ids)))
    write('coverage/modules.csv', summaries)
    totals = []
    for stage in ('BASELINE', 'REFERENCED', 'NEW', 'DIAGNOSTIC', 'ALL'):
        for repo in ('ERP', 'V2', 'ALL'):
            subset = [r for r in tests if (repo == 'ALL' or repo == r['repo'])
                      and (r['stage'] != 'REPEAT' if stage == 'ALL' else r['stage'] == stage)]
            if subset:
                totals.append(dict(stage=stage, repo=repo, **count_tests(subset)))
    write('coverage/test-counts.csv', totals)
    print(summaries[-1])
    print(*(r for r in totals if r['stage'] == 'NEW'), sep='\n')


if __name__ == '__main__':
    results()
