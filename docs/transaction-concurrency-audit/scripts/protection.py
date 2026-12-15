"""Locate lock/CAS/rowcount evidence separately from business interpretation."""
from evidence import *
def build():
    fn=def_index()
    edges=defaultdict(list)
    for r in rows('operations/helpers.csv'):
        for flow in r['flows'].split(','):
            edges[flow].append(r['callee'].split('@')[-1])
    checks={}
    def calls(f):
        if f not in checks:
            checks[f]=[dict(function=f.name,site=loc(f.file,i),code=line.strip(),commit=REV['E'])
                for i,line in enumerate(f.body.splitlines(),f.start)
                if re.search(r'\.rows_affected\(|\b(?:expected_(?:revision|version|state|status|sequence|fingerprint)|lock_[a-z0-9_]+)\b',line)
                and not line.strip().startswith('//')]
        return checks[f]
    items=[];links=defaultdict(list);detail={}
    for k,r in tx.items():
        q=seq(k)
        for address in sorted(set(edges[r['flow']]+[s['owner'] for s in q if s['owner']])):
            for a in calls(fn[address]):
                links[a['site']].append(op(k));detail[a['site']]=a
        evidence=[detail[a] for a in links if op(k) in links[a]]
        def query(rx):return refids(refs(k,rx))
        items.append(dict(lock_id=key('LOCK',k),operation_id=op(k),tx_id=r['tx_id'],isolation=r['isolation'],boundary=r['classification'],
            application_and_guard=r['inside'],advisory=query(r'pg_(?:try_)?advisory|mini_lock_order_edit_history'),
            for_update=query(r'\bFOR (?:NO KEY )?UPDATE\b'),for_share=query(r'\bFOR (?:KEY )?SHARE\b'),
            on_conflict=query(r'\bON CONFLICT'),conditional_or_version=query(r'\b(?:UPDATE|DELETE)\b.*\bWHERE\b.*(?:version|revision|status|state|IS NULL|RETURNING)'),
            returning=query(r'\bRETURNING\b'),affected_rows=docs(a['site'] for a in evidence if 'rows_affected' in a['code']),
            retry='commit_once max 3, faqat QueueReorderConflict' if k=='SEQ-MOVE' else 'legacy moved_order_id bo‘lsa max 3' if k=='SEQUENCE' else 'PG tashqarisi' if r['classification']=='FILE_STATE' else 'Umumiy TX retry isbotlanmadi',
            storage=r['functions'],erp_commit=REV['E']))
    table('locking/protection.csv',items)
    table('locking/checks.csv',(dict(**detail[a],operations=refids(sorted(links[a]))) for a in sorted(links)))
    print(len(items),'operations',len(detail),'lock & validation candidates')
    print({field:sum(r[field]!='—' for r in items) for field in ('advisory','for_update','for_share','on_conflict','returning','affected_rows')})
if __name__=='__main__':build()
