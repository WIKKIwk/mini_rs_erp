"""Build reusable directional matrix. Attach only independently catalogued tests."""
from conflicts import *
def linkdata():
    data=defaultdict(list)
    for file,kind in [('race-conditions/scenarios.csv','race'),('test-coverage/pair-evidence.csv','test')]:
        if not (AUDIT/file).is_file():continue
        for v in rows(file):
            if v.get('pair_id'):data[kind,v['pair_id']].append(v)
    return data
def build():
    items=[];links=linkdata()
    for ix,r,a,b,x,y in combinations():
        pid=pair_code(a,b)
        root='EDGE-'+ix+'-'+pid[5:]
        rr=x==y=='R'
        timing=('A snapshot → tashqi yozuvchi commit → B snapshot. A va B o‘zi bu kalitni yozmaydi' if rr
            else 'A va B ni bir kalit bilan boshlash → A qarori va commit → B qulfdan keyin yoki eski input bilan yozishga urinadi' if 'W' in y and 'W' in x
            else ('B' if x=='R' else 'A')+' o‘zgarishidan oldin va keyin '+('A' if x=='R' else 'B')+' o‘qishini ajrating')
        match=[z for z in links['race',pid] if inv(ix) in z['invariants'].split(',')]
        gap=refids(z['gap_id'] for z in match)
        tests=refids(z['test_id'] for z in links['test',pid] if inv(ix) in z['invariants'].split(','))
        items.append(dict(edge_id=root,pair_id=pid,operation_a=op(a),operation_b=op(b),mode_a=x,mode_b=y,dependence=directions(x,y),resource='RES-'+ix,
            relation=rel(r),row_or_logical_resource=r['row'],shared_invariant=inv(ix),transaction_a=tx[a]['tx_id'],transaction_b=tx[b]['tx_id'],protection=tx[a]['classification']+' / '+tx[b]['classification'],
            locking_or_constraint=r['controls'],ddl_or_rule=r['proof'],ordering=timing,expected=r['rule'],possible_if_uncovered='Faqat tashqi o‘zgarish bo‘lsa eski snapshot' if rr else r['limit'],
            risk_if_broken='READ_ONLY' if rr else r['rank'],sql_a=direction(ix,a)[1],sql_b=direction(ix,b)[1],
            timeline=refids(z['race_id'] for z in match),existing_pair_test=tests if tests!='—' else 'UNKNOWN',
            specification=gap if gap!='—' else 'CONTROL-RR' if rr else 'PROBE-'+root[5:],erp_commit=REV['E']))
    table('operation-conflict-matrix.csv',items)
    print(len(items),'overlaps',Counter('RR only' if v['dependence']=='RR' else 'write' for v in items))
if __name__=='__main__':build()
