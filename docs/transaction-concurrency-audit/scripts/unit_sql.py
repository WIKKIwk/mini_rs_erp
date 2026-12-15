"""Regroup common SQL helpers per alternative caller. Multi-root breadth-first traversal loses extra parents."""
from boundaries import *
def build():
    shared=[]
    for k,x in ops.items():
        if len(dbroots(x))<2:continue
        keep={q['site'] for f,q in active_sql(x)}
        for root in dbroots(x):
            used=set()
            for f in graph([root]):
                for v in statements(f)+list(extra(f)):
                    if v['site'] not in keep or v['site'] in used:continue
                    q=augment(f,v,x)
                    if not allowed(x,f,q):continue
                    used.add(v['site'])
                    shared.append(dict(operation_id=x['id'],unit_id=implid(root),entry=ev(root),via=ev(f),
                        sql_id=stmtid(q),site=q['site'],mode=sqmode(q),commit=REV['E']))
    table('transactions/shared-sql.csv',shared)
    print(len(shared),'SQL links for multiple entry points')
if __name__=='__main__':build()
