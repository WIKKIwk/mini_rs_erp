"""Invariant register and limits. P is local to the indicated predicate."""
from failures import *
grades={'P':'PROTECTED','B':'BUSINESS_DECISION_REQUIRED','S':'STATICALLY_PROVEN','R':'POTENTIAL_RISK','U':'UNKNOWN'}
rules={v['key']:v for v in model('invariant-rules.psv')}
assert rules.keys()==resources.keys() and len(model('invariant-rules.psv'))==len(rules)
def proof(s):return expand(re.sub(r'(?:^|,)(\d{4}):',r' M/\1:',s).strip())
def review():
    f='test-coverage/evidence.csv'
    return rows(f) if (AUDIT/f).is_file() else []
fault_cases={
  'ASSIGN':'ROLES-FILE OFFBOARD','ROLE':'ROLES-FILE','CREDENTIAL':'REVOCATION',
  'GROUP':'OFFBOARD','WORKER':'OFFBOARD','RAW-HISTORY':'UNLINK-HISTORY','BARCODE':'UNLINK-HISTORY',
  'STOCK-PRINT':'REPRINT-TRACE','ALERT':'ALERT-PART','MAP':'MAP-COMP PLAN','TEMPLATE':'MAP-COMP',
  'ORDER':'PLAN','GLOBAL':'STOP-STEP THAW-STEP','LINK':'RECONCILE-LIST','CALC':'CATALOG-STEP',
  'BATCH':'RPS-BOOK RPS-PHYSICAL','EPC':'SCALE-LATE RPS-BOOK RPS-PHYSICAL','STOCK-REV':'SCALE-LATE RPS-BOOK',
  'PALLET':'PALLET-ACK PALLET-LOCK','ACTIVE-PALLET':'PALLET-LOCK','OPENING':'DROP-READ RETURN-END',
  'SESSION':'FINISH-LATE QUEUE-ACK REOPEN-END RECLOSE-END CANCEL-END','QUEUE':'FINISH-LATE QUEUE-ACK CANCEL-END',
  'PROGRESS':'FINISH-LATE RETURN-END','ISSUE':'DECISION-ZERO','MATERIAL':'FINISH-LATE CANCEL-END DECISION-ZERO',
  'WIP':'FINISH-LATE RETURN-END REOPEN-END RECLOSE-END','CLAIM':'RETURN-END CANCEL-END','OUTPUT':'FINISH-LATE',
  'ALLOCATION':'CONSUME-END','AVAILABLE':'CONSUME-END SPLIT-END','SPLIT':'SPLIT-END','CUT':'CUT-END',
  'CUT-EVENT':'CUT-END','CYCLE':'BIN-END','CREDIT':'BIN-END','HISTORY':'DECISION-ZERO QUEUE-ACK CANCEL-END'}
def make():
    race=rows('race-conditions/scenarios.csv')
    errorset={r['case_id']:r for r in rows('failure-scenarios/scenarios.csv')}
    cov=review()
    for i,r in resources.items():
        v=rules[i]
        cs=[s for s in race if inv(i) in s['invariants'].split(',')]
        fs=[errorset[key('FAULT',f)] for f in fault_cases.get(i,'').split()]
        links=[s for s in cov if inv(i) in s['invariants'].split(',')]
        if v['grade']=='S':assert any(s['status']=='STATICALLY_PROVEN' for s in cs+fs),i
        e=proof(r['proof']);assert not list(errors(e)),(i,list(errors(e)))
        qids=refids(s for k in names(r) for s in direction(i,k)[1].split(',') if s.startswith('SQL-'))
        yield dict(invariant_id=inv(i),resource='RES-'+i,relation=rel(r),scope=r['row'],condition=r['rule'],status=grades[v['grade']],
            priority_if_broken=r['rank'],writers=listops(r['writers']),readers=listops(r['readers']),
            db_protection=v['db'],combined_controls=r['controls'],concurrency=v['parallel'],duplicate=v['replay'],failure=v['failure'],
            limits=r['limit'],races=refids(s['race_id'] for s in cs),faults=refids(s['case_id'] for s in fs),
            existing_tests=refids(s['test_id'] for s in links) if links else 'UNKNOWN',
            test_design=v['probe'],gap_ids=refids(s['gap_id'] for s in cs+fs),
            sql_ids=qids,ddl_history=refids(d['ddl_id'] for d in ddl.values() if d['relation']==rel(r)),
            source=e,storage=docs(paths[k]['storage'] for k in r['writers'].split()),**commit())
def build():
    records=list(make());table('invariant-matrix.csv',records)
    print(len(records),'invariants',Counter(r['status'] for r in records),Counter(r['existing_tests']=='UNKNOWN' for r in records))
    listing=[]
    for v,label in [('S','Ko‘rsatilgan shartda aniq cheklov'),('R','Laboratoriyada tekshirilishi kerak'),('B','Biznes kutilmasi ochiq'),('U','Qamrov yetarli emas'),('P','Ko‘rsatilgan holatda himoya')]:
        subset=[r for r in records if r['status']==grades[v]]
        listing+=['## '+label+' ('+str(len(subset))+')','',mdtable(['Invariant','Tekshirilgan kesim','Sinov'],[(s['invariant_id'][4:-4],s['concurrency']+' · '+s['failure'],s['test_design']) for s in subset]),'']
    write('invariants/register.md','# Invariantlar bo‘yicha qisqa ko‘rsatkich\n\n[To‘liq dalil](../invariant-matrix.csv) · [Talqin](README.md)\n\n'+'\n'.join(listing))
if __name__=='__main__':build()
