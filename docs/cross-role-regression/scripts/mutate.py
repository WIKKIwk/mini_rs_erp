#!/usr/bin/env python3
"""Run one-source MES mutations in a fresh copy. Never writes into the source root.

From the selected checkout run via accord-ssd erp or accord-ssd v2.
Use --output on the SSD. Existing build caches may be shared via a separate
CARGO_TARGET_DIR. PostgreSQL suites are never invoked here.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def isolated_copy(root, dest, rust):
    names = ('Cargo.toml Cargo.lock README.md crates src tests examples migrations third_party tools/benchmarks/scanned_roll_plan_fixture.sql'
             if rust else 'pubspec.yaml pubspec.lock lib test assets third_party .dart_tool/package_config.json .dart_tool/package_graph.json')
    for name in names.split():
        src = root / name
        output = dest / name
        if src.is_dir():
            shutil.copytree(src, output, ignore=shutil.ignore_patterns('.git', 'build', 'target', '.dart_tool'))
        else:
            output.parent.mkdir(exist_ok=True, parents=True)
            shutil.copyfile(src, output)
    if not rust:
        config = json.loads((dest / '.dart_tool/package_config.json').read_text())
        project = next(p for p in config['packages'] if p['name'] == 'accord_mobile_v2')
        if project['rootUri'] != '../':
            raise RuntimeError('Package resolution does not point at the copied lib/')


def invoke(args, work, log, timeout, env):
    with log.open('w') as stream:
        try:
            result = subprocess.run(args, cwd=work, timeout=timeout, env=env,
                                    stdout=stream, stderr=subprocess.STDOUT)
        except subprocess.TimeoutExpired:
            return 'TIMEOUT', log.read_text(errors='replace')
    return result.returncode, log.read_text(errors='replace')


def parse_json_lines(raw):
    for line in raw.splitlines():
        if line.startswith('{'):
            try:
                yield json.loads(line)
            except json.JSONDecodeError:
                continue


def rust_run(work, spec, log, env, timeout):
    if spec.get('_binary'):
        return rust_tests(work,spec,log,env,timeout,spec['_binary'])
    target = spec.get('cargo_test')
    if target and (not re.fullmatch('[a-z0-9_]+',target) or not (work/'tests'/(target+'.rs')).is_file()):
        raise ValueError('Unknown Cargo test target')
    select = ['--test',target] if target else ['--lib']
    cmd = ['cargo', 'test', '--locked', '--offline', '--features', 'verification',
           *select, '--no-run', '--message-format=json']
    result, text = invoke(cmd, work, log.with_suffix('.build'), timeout, env)
    if result != 0:
        return {'error': 'TIMEOUT' if result == 'TIMEOUT' else 'COMPILE_ERROR'}
    paths = [item['executable'] for item in parse_json_lines(text)
             if item.get('reason') == 'compiler-artifact' and item.get('executable')
             and item['target']['name'] == (target or 'mini_rs_erp')
             and ('test' if target else 'lib') in item['target']['kind']]
    if len(paths) != 1:
        return {'error': 'INVALID'}
    if spec.get('_reuse'):
        spec['_binary'] = paths[0]
    return rust_tests(work,spec,log,env,timeout,paths[0])


def rust_tests(work,spec,log,env,timeout,binary):
    results = {}
    for key in ['old', 'new']:
        command = [binary, '--test-threads=1', *spec[key]]
        if key == 'old':
            command.extend(['--skip', 'cross_role::'])
        rc, raw = invoke(command, work, log.with_suffix('.' + key), timeout, env)
        if rc == 'TIMEOUT':
            return {'error': rc}
        passed = re.findall(r'^test (.+?) \.\.\. ok$', raw, re.M)
        failed = re.findall(r'^test (.+?) \.\.\. FAILED$', raw, re.M)
        if not (passed or failed) or (bool(rc) != bool(failed)) or 'test result:' not in raw:
            return {'error': 'INVALID'}
        results[key] = dict(passed=passed, failed=failed,
                            detail=raw.split('failures:\n', 1)[-1] if failed else '')
    return results


def dart_run(work, spec, log, env, timeout):
    args = ['flutter', 'test', '--no-pub', '--concurrency=1', '--reporter', 'json', *spec['files']]
    if spec.get('pattern'):
        args.extend(['--name', spec['pattern']])
    rc, raw = invoke(args, work, log, timeout, env)
    if rc == 'TIMEOUT':
        return {'error': rc}
    suites, cases, errors = {}, {}, {}
    results = {k: dict(passed=[], failed=[], detail='') for k in ['old', 'new']}
    for row in parse_json_lines(raw):
        kind = row.get('type')
        if kind == 'suite':
            s = row['suite']
            suites[s['id']] = Path(s['path']).name
        if kind == 'testStart':
            test = row['test']
            cases[test['id']] = suites[test['suiteID']] + ' / ' + test['name']
        if kind == 'print' and 'Expected:' in row.get('message', ''):
            errors[row['testID']] = row['message'].split('Expected:',1)[-1][:500]
        if kind == 'error':
            errors[row['testID']] = errors.get(row['testID'], '') + '\n' + row.get('error', '')
        if kind != 'testDone' or row.get('hidden') or row.get('skipped'):
            continue
        name = cases[row['testID']]
        if ' / loading ' in name:
            return {'error': 'COMPILE_ERROR'}
        key = 'new' if re.search(spec['new'], name) else 'old'
        group = results[key]
        if row['result'] == 'success':
            group['passed'].append(name)
        else:
            group['failed'].append(name)
            group['detail'] += name + '\n' + errors.get(row['testID'], '') + '\n'
    if any(not (g['passed'] or g['failed']) for g in results.values()):
        return {'error': 'COMPILE_ERROR' if 'Error:' in raw else 'INVALID'}
    if bool(rc) != any(g['failed'] for g in results.values()):
        return {'error': 'INVALID'}
    return results


def tests(result, side):
    group = result[side]
    return sorted(group['passed'] + group['failed'])


def green(result):
    return 'error' not in result and all(not result[k]['failed'] and result[k]['passed']
                                        for k in ['old', 'new'])


def campaign(root, work, spec, output, timeout):
    if (work.resolve() == root.resolve() or (work/'.git').exists()
            or root.resolve() in work.resolve().parents):
        raise ValueError('Use a separate disposable copy')
    rust = spec['repo'] == 'ERP'
    run = rust_run if rust else dart_run
    env = {**os.environ, 'MOBILE_API_CALCULATE_ORDER_STORE_PATH': ':memory:',
           'MOBILE_API_CALCULATE_MATERIAL_STORE_PATH': ':memory:',
           'CARGO_PROFILE_TEST_DEBUG': '0', 'CARGO_BUILD_JOBS': '1'}
    for k in list(env):
        if 'DATABASE_URL' in k:
            env.pop(k)
    env.pop('MES_TEST_MUTANT', None)
    output.mkdir(exist_ok=True, parents=True)
    before = run(work, spec, output / 'before', env, timeout)
    (output / 'before.json').write_text(json.dumps(before, indent=2))
    if not green(before):
        raise RuntimeError(f'Baseline not green. Inspect {output}/before*')
    if set(tests(before,'old')) & set(tests(before,'new')):
        raise RuntimeError('Old and new tests overlap')
    # Mutant schemata compile a set of exclusive, local alternative expressions
    # once. Each child process activates one ID. Never share state across runs.
    if spec.get('schema'):
        return schema_campaign(root,work,spec,output,timeout,env,before)
    for item in spec['changes']:
        code = item['id']
        path = (work / item['path']).resolve()
        source = (root / item['path']).resolve()
        if work.resolve() not in path.parents or path.samefile(source) or path.stat().st_nlink != 1:
            raise RuntimeError('Unsafe mutation target')
        raw = path.read_text()
        if digest(path) != digest(source) or raw.count(item['find']) != 1 or item['find'] == item['replace']:
            raise RuntimeError(f'Non-unique, ineffective or stale mutation {code}')
        location = raw[:raw.index(item['find'])].count('\n') + 1
        prior = digest(path)
        started = time.monotonic()
        try:
            path.write_text(raw.replace(item['find'], item['replace'], 1))
            result = run(work, spec, output / code, env, timeout)
        finally:
            path.write_text(raw)
        if digest(path) != prior or digest(source) != prior:
            raise RuntimeError(f'Source mismatch after {code}')
        record(item,location,prior,started,result,before,output)
    restored = run(work, spec, output / 'restored', env, timeout)
    (output / 'restored.json').write_text(json.dumps(restored, indent=2))
    if not green(restored) or any(tests(restored,k) != tests(before,k) for k in ('old','new')):
        raise RuntimeError('Restored control is not green or test selection changed')
    print('Restored',len(tests(restored,'old')),len(tests(restored,'new')),flush=True)



def record(item,location,prior,started,result,before,output):
    code = item['id']
    row = dict(id=code, file=item['path'], line=location, original_sha256=prior,
               seconds=round(time.monotonic()-started, 2), result=result)
    for side in ['old','new']:
        if 'error' in result:
            status = result['error']
        elif tests(result,side) != tests(before,side):
            status = 'INVALID'
        elif not result[side]['failed']:
            status = 'SURVIVED'
        elif re.search(item.get(side+'_failure',item['failure']),result[side]['detail']):
            status = 'KILLED'
        else:
            status = 'INVALID'
        row[side] = status
    (output / (code+'.json')).write_text(json.dumps(row, indent=2, ensure_ascii=False))
    print(code,row['old'],row['new'],row['seconds'],flush=True)


def schema_campaign(root,work,spec,output,timeout,env,before):
    if spec['repo'] != 'ERP':
        raise ValueError('Rust schemata only')
    items = {item['id']:item for item in spec['changes']}
    if len(items) != len(spec['changes']):
        raise ValueError('Duplicate mutation ID')
    originals, variants, locations, digests = {}, {}, {}, {}
    for change in spec['schema']:
        path = (work / change['path']).resolve()
        source = (root / change['path']).resolve()
        if work.resolve() not in path.parents or path.samefile(source) or path.stat().st_nlink != 1:
            raise RuntimeError('Unsafe mutation target')
        raw = path.read_text()
        if digest(path) != digest(source) or raw.count(change['find']) != 1:
            raise RuntimeError('Schema target changed: ' + change['find'])
        originals[path] = raw
        digests[path] = digest(path)
        replacement = change['variant']
        for key in re.findall(r'@([A-Z]+[0-9]+)@', replacement):
            if key not in items or items[key]['path'] != change['path'] or key in locations:
                raise RuntimeError('Invalid switch ' + key)
            locations[key] = raw[:raw.index(change['find'])].count('\n')+1
            replacement = replacement.replace('@'+key+'@',
                '(std::env::var("MES_TEST_MUTANT").ok().as_deref() == Some("'+key+'"))')
        variants[path] = variants.get(path,raw).replace(change['find'],replacement,1)
    if locations.keys() != items.keys():
        raise RuntimeError('Incomplete schema')
    try:
        for path, changed in variants.items():
            path.write_text(changed)
        compiled = dict(spec,_reuse=True)
        control = rust_run(work,compiled,output/'control',env,timeout)
        (output/'control.json').write_text(json.dumps(control,indent=2))
        if not green(control) or any(tests(control,k)!=tests(before,k) for k in ('old','new')):
            raise RuntimeError('Schema is not neutral without a selected ID')
        for code,item in items.items():
            started = time.monotonic()
            result = rust_run(work,compiled,output/code,dict(env,MES_TEST_MUTANT=code),timeout)
            record(item,locations[code],digests[(work/item['path']).resolve()],
                   started,result,before,output)
    finally:
        for path, original in originals.items():
            path.write_text(original)
            if digest(path) != digests[path] or digest(root/path.relative_to(work)) != digests[path]:
                raise RuntimeError('Source mismatch after schema')
    restored = rust_run(work,spec,output/'restored',env,timeout)
    (output/'restored.json').write_text(json.dumps(restored,indent=2))
    if not green(restored) or any(tests(restored,k)!=tests(before,k) for k in ('old','new')):
        raise RuntimeError('Restored tests failed')
    print('Restored',len(tests(restored,'old')),len(tests(restored,'new')),flush=True)

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('plan',type=Path)
    parser.add_argument('--output',required=True,type=Path)
    parser.add_argument('--timeout',type=int,default=1800)
    args = parser.parse_args()
    spec = json.loads(args.plan.read_text())
    root = Path.cwd().resolve()
    if root.name != ('mini_rs_erp' if spec['repo']=='ERP' else 'accord_mobile_v2'):
        parser.error('Run from the relevant repository')
    output = args.output.resolve()
    if root == output or root in output.parents:
        parser.error('Use an external evidence directory')
    with tempfile.TemporaryDirectory(prefix='cross-role-mutant-') as folder:
        work = Path(folder)
        isolated_copy(root,work,spec['repo']=='ERP')
        campaign(root,work,spec,output,args.timeout)
