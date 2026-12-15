#!/usr/bin/env python3
"""Recompute per-cohort denominators from the historical paths and current ledger."""
import csv
from collections import Counter
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
# Operations are a fixed counting boundary, not inferred transitions/ownership
# just because the scenario text mentions a worker, a machine or a batch.
TRANSITIONS = set('''
START PAUSE SHIFT RESUME REPAUSE TEMP TEMPRESUME CANCEL REOPEN RECLOSE
PREFLIGHT FINISH FREEZE UNFREEZE EARLY APPROVE TRANSFER CUTSTART CUTPAUSE
CUTCTRL PREVERSE VOID MERGE SPLICEBACK RETURN TOOLSTART TOOLBACK
SEAL UNSEAL PACK UNPACK TRANSREQ TRANSIT TRANSVOID
'''.split())
OWNERSHIP = set('''
SHIFT RESUME REPAUSE TEMP TEMPRESUME CANCEL SCANHISTORY RETURN REOPEN RECLOSE
TRANSFER MACHINE WIP OPENING MERGE SPLICEBACK REMAINDER CORRECT REPRINT OUTPUT
TEAM WORKER CUTSTART CUTPAUSE CUTCTRL CUTROLL PRECEIPT PCONSUME PREVERSE
SPLIT SPLITQR LINK UNLINK DELIVERY INTAKE SELFUSE LAYER BATCH QRIN PAINTDONE
TOOLSTART TOOLBACK TOOLSET TOOLSTORE ACTIVEPAL PALITEM PALMOVE SEAL PALNEXT
UNSEAL PALIN SINGLEIN RAWPAL PACK UNPACK WHASSIGN PLACE TRANSREQ TRANSIT TRANSVOID
'''.split())


def read(path):
    with (BASE / path).open(encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f))


def write(path, entries):
    with (BASE / path).open('w', encoding='utf-8', newline='') as f:
        writer = csv.DictWriter(f, list(entries[0]), lineterminator='\n')
        writer.writeheader()
        writer.writerows(entries)


def calculate():
    data = read('coverage-after.csv')
    before = {r['scenario_id']: r for r in read('coverage-before.csv')}
    paths = [set(row['scenario_ids'].split()) for row in read('../cross-role-matrix/role-pairs/paths.csv')]
    mutations = read('mutation-results.csv')
    original = [r for r in read('scenario-test-map.csv')
                if r['origin']=='EXISTING' and r['verified']=='YES']
    old_pass = {r['scenario_id'] for r in original if r['match']=='DIRECT'}
    old_pg = {r['scenario_id'] for r in original if r['layer']=='POSTGRES'
              and r['match']=='DIRECT'}
    all_rows = {r['scenario_id']:r for r in data if r['expected_business']!='NOT_APPLICABLE'}
    assert len(all_rows) == 2553 and len(paths) == 2009
    assert Counter(s for group in paths for s in group) == Counter(all_rows.keys())
    cohorts = {
        'ALL': lambda r: True,
        'AUDIT_KNOWN': lambda r: r['expected_business'] != 'UNKNOWN',
        'P0': lambda r: r['priority']=='P0',
        'P1': lambda r: r['priority']=='P1',
        'TARGET': lambda r: r['selected']=='YES',
        'TARGET_P0': lambda r: r['selected']=='YES' and r['priority']=='P0',
        'TARGET_P1': lambda r: r['selected']=='YES' and r['priority']=='P1',
        'REVALIDATED': lambda r: r['selected']=='YES' and r['validation']=='SUPPORTED',
        'NEW_TESTS': lambda r: int(r['new_tests'])>0,
    }
    metrics, mutant_counts = [], []
    for label, match in cohorts.items():
        ids = {sid for sid,row in all_rows.items() if match(row)}
        earlier = {sid for sid in ids if all_rows[sid]['coverage_before']=='COVERED'}
        final = {sid for sid in ids if all_rows[sid]['coverage_after']=='COVERED'}
        def count(name, old, new, total):
            metrics.append(dict(cohort=label, metric=name, before=old, after=new, denominator=total,
                                before_pct=round(100*old/total,2) if total else '',
                                after_pct=round(100*new/total,2) if total else ''))
        def metric(name, include):
            subset = {sid for sid in ids if include(all_rows[sid])}
            count(name,len(earlier & subset),len(final & subset),len(subset))
        metric('SCENARIO', lambda r: True)
        selected_paths = [path & ids for path in paths if path & ids]
        count('ROLE_PATH', sum(g<=earlier for g in selected_paths),
              sum(g<=final for g in selected_paths),len(selected_paths))
        for result in ('ALLOWED','DENIED','CONDITIONAL'):
            metric(result,lambda r:r['expected_business']==result)
        metric('TRANSITION',lambda r:r['operation_id'] in TRANSITIONS)
        metric('OWNERSHIP',lambda r:r['operation_id'] in OWNERSHIP)
        metric('CROSS_ROLE',lambda r:len({a.strip().split('#')[0] for a in r['actor_path'].split('→')})>1)
        metric('SAME_ROLE_OTHER_EMPLOYEE',lambda r:len({a.strip().split('#')[0] for a in r['actor_path'].split('→')})==1 and len(set(r['actor_path'].split(' → ')))>1)
        count('OBSERVED',sum(before[k]['actual_verified'] not in ('UNKNOWN','NOT_APPLICABLE') for k in ids),
              sum(before[k]['actual_verified'] not in ('UNKNOWN','NOT_APPLICABLE') or all_rows[k]['runtime_status']=='VERIFIED' for k in ids),len(ids))
        count('PASSING_DIRECT',len(ids & old_pass),sum(all_rows[k]['runtime_status']=='VERIFIED' for k in ids),len(ids))
        count('POSTGRES_VERIFIED',len(ids & old_pg),sum(all_rows[k]['pg_runtime']=='VERIFIED' for k in ids),len(ids))
        for repo, column in [('ERP','erp_runtime'),('V2','v2_runtime')]:
            for kind in ['DIRECT','ANY_TESTED_LAYER']:
                accepted={'VERIFIED'} if kind=='DIRECT' else {'VERIFIED','LAYER_ONLY'}
                initial = {r['scenario_id'] for r in original if r['repository']==repo
                           and (r['match']=='DIRECT' or kind=='ANY_TESTED_LAYER')}
                count(repo+'_'+kind, len(ids & initial),
                      sum(all_rows[k][column] in accepted for k in ids),len(ids))
        for repo in ('ALL','ERP','V2'):
            cases=[item for item in mutations if (repo=='ALL' or item['repo']==repo)
                   and set(item['scenario'].split()) & ids]
            for group in ('before','new','after'):
                statuses=Counter(i[group] for i in cases)
                denom=statuses['KILLED']+statuses['SURVIVED']
                mutant_counts.append(dict(cohort=label,repo=repo,suite=group,total=len(cases),
                    denominator=denom,score_pct=round(100*statuses['KILLED']/denom,2) if denom else '',
                    **{s:statuses[s] for s in ('KILLED','SURVIVED','EQUIVALENT','INVALID','COMPILE_ERROR','TIMEOUT','NOT_EXECUTED')}))
    write('coverage/metrics.csv',metrics)
    write('coverage/mutation-scores.csv',mutant_counts)
    for m in metrics:
        if m['cohort'] in ('ALL','P0','P1','TARGET') and m['metric'] in ('SCENARIO','PASSING_DIRECT'):
            print(m['cohort'],m['metric'],m['before'],m['after'],m['denominator'])


if __name__ == '__main__':
    calculate()
