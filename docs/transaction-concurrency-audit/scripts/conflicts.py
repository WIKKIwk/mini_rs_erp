"""Resource-driven, not a product of routes. The allowlist is reviewed against statement references."""
from evidence import *
resources={r['key']:r for r in model('resources.psv')}
assert len(resources)==len(model('resources.psv'))
def inv(code):return key('INV',code)
def pair(a,b):return tuple(sorted((a,b)))
def pair_code(a,b):
    return 'PAIR-'+hashlib.sha256(('/'.join(pair(a,b))).encode()).hexdigest()[:9].upper()
def names(r):return r['writers'].split()+r['readers'].split()
def rel(r):return r['relation'] if r['relation'].startswith('@') else 'mini_'+r['relation']
def direction(resource,k):
    r=resources[resource];table=rel(r)
    assert k in ops and k in names(r)
    write=k in r['writers'].split()
    if resource in {'ASSIGN','ROLE'}:
        if write:
            site={'ASSIGN':'66-75','REZKA-ASSIGN':'66-75','ROLE':'53-58','WORKER-OFF':'77-85'}[k]
            return ('RW' if k=='REZKA-ASSIGN' else 'W'),'E:src/store/role_store.rs:'+site
        if resource=='ROLE':return 'R','E:src/core/admin/service/roles.rs:62-75'
        site='cancel_start.rs:22' if k=='CANCEL' else 'queue_actions.rs:155-175'
        return 'R','E:src/http/handlers/admin/production_maps/'+site
    if resource=='LAYER' and k in ['FINISH','APPROVE']:
        return 'R','TRIGGER E:migrations/postgres/0217_layer_roll_readings.sql:24-41'
    modes=access[k][table]
    tag=('R' if 'R' in modes else '')+('W' if write else '')
    assert tag and (not write or set(modes)-{'R'}),(resource,k)
    return tag,refids(item for mode in 'IUDR' if mode=='R' or write for item in modes.get(mode,[]))
def feasible(key,a,b):
    # Remove incompatible apparatus reports; they can share helper code but never the same session.
    exclusive=[{'BOSMA'},{'LAM','LAM-SHIFT','REMAINDER'},{'REZKA'}]
    if key in ('REPORT','WASTE'):
        i,j=[next((i for i,g in enumerate(exclusive) if k in g),None) for k in (a,b)]
        if i!=None and j!=None and i!=j:return False
    # Material lot physical identity is different from the production WIP ID.
    if {a,b}=={'MERGE','SPLIT'}:return False
    return True
def members():
    seen=set()
    for resource,r in resources.items():
        assert len(set(names(r)))==len(names(r))
        for k in names(r):
            tag,proof=direction(resource,k)
            if 'W' in tag:seen.add(k)
            yield dict(resource_id='RES-'+resource,operation_id=op(k),mode=tag,relation=rel(r),row_or_predicate=r['row'],invariant=inv(resource),sql_or_other_evidence=proof,handler=paths[k]['handler'],unit=tx[k]['storage_units'],commit=REV['E'])
    assert seen==set(ops),set(ops)-seen
def directions(a,b):
    return ','.join(x+y for x in a for y in b)
def combinations():
    for ix,r in resources.items():
        for a,b in itertools.combinations_with_replacement(sorted(names(r)),2):
            x,y=[direction(ix,k)[0] for k in (a,b)]
            if not feasible(ix,a,b) or (a==b and x==y=='R'):continue
            yield ix,r,a,b,x,y
def summary():
    groups=defaultdict(list)
    for ix,r,a,b,x,y in combinations():groups[a,b].append((ix,x,y))
    return groups
def build():
    entries=list(members())
    table('locking/resources.csv',entries)
    groups=summary()
    items=[]
    for (a,b),g in sorted(groups.items()):
        tags=sorted({i for ix,x,y in g for i in directions(x,y).split(',')})
        items.append(dict(pair_id=pair_code(a,b),operation_a=op(a),operation_b=op(b),modes=','.join(tags),resources=refids('RES-'+i for i,x,y in g),
            kind='READ_ONLY_OVERLAP' if tags==['RR'] else 'SELF' if a==b else 'CROSS',erp_commit=REV['E']))
    assert len(set(i['pair_id'] for i in items))==len(items)
    table('race-conditions/pairs.csv',items)
    print(len(resources),'resources',len(entries),'mappings',sum(map(len,groups.values())),'links',len(groups),'pairs',Counter(i['kind'] for i in items))
    print('Directions',Counter(t for i in items for t in i['modes'].split(',')))
if __name__=='__main__':build()
