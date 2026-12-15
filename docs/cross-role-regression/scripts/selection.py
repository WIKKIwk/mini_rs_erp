#!/usr/bin/env python3
"""Print native commands for a CR. Does not launch apps, servers or tests."""
import argparse
import csv
from pathlib import Path
import re
import shlex
from collections import defaultdict

ROOT = Path(__file__).resolve().parents[1]


def select(keys, repo=None):
    with (ROOT / 'coverage-after.csv').open(encoding='utf-8', newline='') as f:
        inventory = {r['scenario_id']:r for r in csv.DictReader(f)}
    if set(keys) - inventory.keys():
        raise ValueError('Unknown scenario ' + ', '.join(sorted(set(keys) - inventory.keys())))
    with (ROOT / 'scenario-test-map.csv').open(encoding='utf-8', newline='') as f:
        source = [r for r in csv.DictReader(f) if r['scenario_id'] in keys
                  and r['origin']=='NEW' and (repo is None or r['repository']==repo)]
    commands, excluded = defaultdict(set), set()
    for row in source:
        status = row['runtime_status']
        layer = row['layer']
        case = row['executed_test']
        if status != 'PASSED' or layer=='POSTGRES':
            excluded.add((row['scenario_id'], layer, status, row['test_function']))
            continue
        target = row['execution_target']
        if not case or not target:
            raise ValueError('Missing test target for ' + row['scenario_id'])
        commands[row['repository'],target].add(case)
    for key in sorted(set(keys)):
        print(key, inventory[key]['status'], inventory[key]['operation'])
    for (platform, target), cases in sorted(commands.items()):
        if platform=='ERP':
            select_target = ['--lib'] if target=='src/lib.rs' else ['--test', Path(target).stem]
            command = ['accord-ssd','erp','cargo','test','--offline','--locked','--features',
                       'verification',*select_target,'--','--exact','--test-threads=1',*sorted(cases)]
            env = ('MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: '
                   'MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: ')
        else:
            pattern = '^(?:' + '|'.join(re.escape(s) for s in sorted(cases)) + ')$'
            command = ['accord-ssd','v2','flutter','test','--no-pub','--concurrency=1',
                       target,'--name',pattern]
            env = ''
        print(f'\n# {platform} · {len(cases)}')
        print(env + shlex.join(command))
    for entry in sorted(excluded):
        print('#', *entry)
    if not commands:
        print('# No passing standalone regression selected.')


if __name__ == '__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scenario',nargs='+')
    parser.add_argument('--repo',choices=['ERP','V2'])
    args=parser.parse_args()
    try:
        select(args.scenario,args.repo)
    except ValueError as error:
        parser.error(str(error))
