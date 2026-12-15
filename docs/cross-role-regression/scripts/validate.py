#!/usr/bin/env python3
"""Cross-check the CSV ledgers, real test names, execution and mutation evidence."""
import argparse
import csv
import re
from collections import Counter, defaultdict
from functools import lru_cache
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
ERP = BASE.parents[1]
ROOTS = {'ERP': ERP, 'V2': ERP.parent / 'accord_mobile_v2'}


def rows(name):
    with (BASE / name).open(encoding='utf-8', newline='') as source:
        yield from csv.DictReader(source)


def unique(data, key, label, errors):
    result = {}
    for row in data:
        value = row[key]
        if value in result:
            errors.append(f'{label}: duplicate {value}')
        result[value] = row
    return result


@lru_cache(maxsize=None)
def content(path):
    return path.read_text(encoding='utf-8')


def has_test(repo, path, name):
    text = content(path)
    if repo == 'ERP':
        for fn in re.finditer(r'\bfn\s+' + re.escape(name) + r'\s*\(', text):
            # Helper declarations without a test attribute cannot anchor coverage.
            attrs = text[max(0,fn.start()-600):fn.start()].rsplit('}',1)[-1]
            if re.search(r'#\[\s*(?:[a-zA-Z_]+::)?test\b', attrs):
                return True
        return False
    if ' · ' not in name:
        return False
    kind, title = name.split(' · ', 1)
    if kind not in ('test', 'testWidgets'):
        return False
    # Adjacent Dart literals and nested punctuation are valid in test titles.
    text = re.sub(r"""['"]\s*\n\s*['"]""", '', text)
    return any(title in match.group(1) for match in re.finditer(
        r'\b' + kind + r'\s*\(\s*(.{1,500}?)\s*,\s*\(', text, re.S))


def validate(repo=None):
    issues = []
    matrix = unique(rows('../cross-role-matrix/matrix.csv'), 'scenario_id', 'audit', issues)
    start = unique(rows('coverage-before.csv'), 'scenario_id', 'before', issues)
    end = unique(rows('coverage-after.csv'), 'scenario_id', 'after', issues)
    if set(matrix) != set(start) or set(matrix) != set(end):
        issues.append('Scenario inventory is not identical across before, after and audit')
    for key, entry in start.items():
        if any(matrix.get(key, {}).get(k) != v for k, v in entry.items()):
            issues.append(f'{key}: baseline drift')
    runs = list(rows('test-execution.csv'))
    execution = {(r['repo'], r['test'], r['status'], r['suite']) for r in runs}
    mapped_runs = set()
    targets = {(r['repo'],r['test'],r['suite'],r.get('target')) for r in runs}
    mutations = unique(rows('mutation-results.csv'), 'id', 'mutations', issues)
    found = defaultdict(list)
    keys = set()
    sources = set()
    for row in rows('scenario-test-map.csv'):
        key = row['scenario_id']
        if key not in matrix:
            issues.append(f'{key}: unknown scenario')
            continue
        identity = (key, row['repository'], row['test_file'], row['test_function'], row['variant'])
        if identity in keys:
            issues.append(f'{key}: duplicate mapping {identity[2:]}')
        keys.add(identity)
        found[key].append(row)
        platform = row['repository']
        if platform not in ROOTS:
            issues.append(f'{key}: unknown repository {platform}')
            continue
        status = row['runtime_status']
        if status in ('PASSED', 'FAILED') and (
                platform, row['executed_test'], status, row['suite']) not in execution:
            issues.append(f'{key}: missing {status} run for {row["test_function"]}')
        if row['verified'] == 'YES' and (status != 'PASSED' or row['match'] in ('NEARBY','CONFLICT')):
            issues.append(f'{key}: false VERIFIED {status}')
        if row.get('execution_target') and (platform, row['executed_test'], row['suite'],
                                            row['execution_target']) not in targets:
            issues.append(f'{key}: wrong execution target')
        if row['origin'] == 'NEW':
            mapped_runs.add((platform, row['executed_test'], status, row['suite']))
        if row['origin'] == 'NEW' and status == 'PASSED':
            if platform == 'ERP' and row['executed_test'].split('::')[-1] != row['test_function']:
                issues.append(f'{key}: unrelated Rust function')
            if platform == 'V2' and row['variant'] != row['executed_test']:
                issues.append(f'{key}: unrelated Flutter variant')
        if not row['assertions'] or not row['test_function'] or not row['test_file']:
            issues.append(f'{key}: incomplete mapping')
        for code in row['mutation_ids'].split():
            if code not in mutations:
                issues.append(f'{key}: missing mutation {code}')
        if repo and repo != platform:
            continue
        path = (ROOTS[platform] / row['test_file']).resolve()
        if ROOTS[platform] not in path.parents or not path.is_file():
            issues.append(f'{key}: missing or invalid source {path}')
            continue
        source = (platform,path,row['test_function'])
        if source not in sources and not has_test(*source):
            issues.append(f'{key}: no such test {path.name} / {source[2]}')
        sources.add(source)
    for run in runs:
        if run.get('stage') == 'NEW' and (run['repo'],run['test'],run['status'],run['suite']) not in mapped_runs:
            issues.append(f'Unmapped new test {run["suite"]} / {run["test"]}')
    for key, row in end.items():
        references = found[key]
        if matrix.get(key,{}).get('expected_business') != row['expected_business']:
            issues.append(f'{key}: expected business changed')
        if 'test_coverage' in start.get(key,{}) and start[key]['test_coverage'] != row['coverage_before']:
            issues.append(f'{key}: initial coverage changed')
        if any(r.get('coverage_after',row['coverage_after']) != row['coverage_after'] for r in references):
            issues.append(f'{key}: mapping disagrees with coverage')
        if row['expected_business']=='UNKNOWN' and row['validation'] != 'UNKNOWN':
            issues.append(f'{key}: inferred an unknown requirement')
        if row['coverage_after'] == 'COVERED' and not any(
                r['match'] == 'DIRECT' for r in references):
            issues.append(f'{key}: marked covered without a direct test')
        if row['runtime_status'] == 'VERIFIED' and not any(
                r['verified'] == 'YES' and r['match']=='DIRECT' for r in references):
            issues.append(f'{key}: verified without a direct successful run')
        if row['pg_runtime'] == 'VERIFIED' and not any(
                r['verified'] == 'YES' and r['layer']=='POSTGRES' for r in references):
            issues.append(f'{key}: no PostgreSQL execution')
        if row['coverage_before'] != row['coverage_after'] and row['coverage_after']=='COVERED':
            if row['validation'] != 'SUPPORTED' or not any(
                    r['origin']=='NEW' and r['match']=='DIRECT' and r['runtime_status']=='PASSED'
                    for r in references):
                issues.append(f'{key}: unjustified promotion')
        if row['validation']=='UNKNOWN' and row['expected_business']!='UNKNOWN':
            issues.append(f'{key}: unknown decision overwritten')
    for code,item in mutations.items():
        if item['after']=='KILLED' and (item['restored']!='PASSED' or item['original']!='PASSED'
                                        or not item['failure']):
            issues.append(f'{code}: killed without controls and failure')
    print(f'{len(matrix)} scenarios, {len(keys)} mappings, {len(sources)} source tests, '
          f'{len(mutations)} mutations, {len(issues)} errors')
    return issues


if __name__ == '__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--repo',choices=ROOTS)
    args=parser.parse_args()
    errors=validate(args.repo)
    for error in errors[:30]:
        print(error)
    raise SystemExit(bool(errors))
