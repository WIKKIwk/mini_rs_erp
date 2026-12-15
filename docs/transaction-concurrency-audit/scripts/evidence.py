"""Common CSV joins. All inputs come from this audit or the pinned source trees."""
from source import *
def model(filename):
    with (AUDIT/'models'/filename).open(newline='') as s:
        data=list(csv.DictReader(s,delimiter='|'))
    for i,r in enumerate(data,2):
        assert None not in r and None not in r.values(), (filename,i,r)
    return data
def key(prefix,slug):return prefix+'-'+slug+'-001'
def op(k):return key('OP',k)
def slug(op_id):return op_id[3:-4]
def commit():return dict(erp_commit=REV['E'],mobile_commit=REV['V'])
def as_map(p,field):
    data=rows(p)
    r={v[field]:v for v in data}
    assert len(r)==len(data),p
    return r
def byop(p):return {slug(k):r for k,r in as_map(p,'operation_id').items()}
ops={x['slug']:x for x in model('actions.psv')}
paths=byop('operations/paths.csv')
tx=byop('transaction-boundaries.csv')
sql=as_map('operations/sql.csv','sql_id')
ddl=as_map('postgresql/ddl.csv','ddl_id')
rw=byop('operations/read-write.csv')
assert ops.keys()==paths.keys()==tx.keys()==rw.keys()
access=defaultdict(lambda:defaultdict(lambda:defaultdict(list)))
uses=defaultdict(list)
for r in rows('operations/operation-sql.csv'):
    k=slug(r['operation']);idx=r['sql_id'];uses[k].append(idx)
    for v in r['access'].split(','):
        if v:
            a,t=v.split(':')
            access[k][t][a].append(idx)
def source_of(k):return paths[k]['handler']+' → '+paths[k]['storage']
def refids(ids,sep=','):return join(ids,sep) or '—'
def seq(k):return list(map(sql.get,uses[k]))
def refs(k,rx,field='statement'):
    return [q['sql_id'] for q in seq(k) if re.search(rx,q[field],re.I)]
def listops(slugs):return refids(op(k) for k in slugs.split())
def docs(items):return join(items) or '—'
def codelex(p):
    _,f,n=p.split(':')
    return f,int(n.split('-')[0])
def def_index():
    return {f.at:f for f in data('E')+data('V')}
def mdcell(s):return str(s).replace('|','&#124;').replace('\n','<br>')
def mdrow(*fields):return '| '+' | '.join(map(mdcell,fields))+' |'
def mdtable(headers,entries):
    return '\n'.join([mdrow(*headers),mdrow(*['---']*len(headers))]+[mdrow(*line) for line in entries])
def group_rules(fn,field='operations'):
    m={}
    for i,r in enumerate(model(fn),2):
        for k in r[field].split():
            assert k not in m and k in ops,(fn,i,k)
            m[k]=r
    return m
