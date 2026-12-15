"""Limited PostgreSQL helper expansion. No name-only match for generic cross-store calls."""
from catalog import *
def portion(p):
    return re.sub(r'^(?:src/db/postgres_)?(production_map|inventory_movements|preparation|mini_order|order_reset|worker_group|warehouse|qolip|gscale_receipt|raw_material_split|waste_bins|chat|canonical_apparatus|calculate_order|rps_batch)(?:_parts|_impl_parts|_store|_helpers|_trait_impl_parts|[/\.]).*$',r'\1',p)
def clean(f):
    return STR.sub('""',re.sub(r'(?m)^\s*//.*$','',f.body))
def valid(f):
    return f.file.startswith('src/db/postgres_') and isprod(f) and not re.search(r'(?:^|/)(?:.*tests.*|test_.*)\.rs$',f.file) and not re.search(r'(?i)#\[(?:tokio::|sqlx::)?test', '\n'.join(lines(f.file)[max(0,f.start-4):f.start-1]))
dbnames=defaultdict(list)
for f in E:
    if valid(f):dbnames[f.name].append(f)
black=set('as_str map push get begin execute commit as_ref collect new from validate default now clone fmt parse row decode code with into read write text id role_code err try_from any load_all role actor to_string error is_some store status name parse_json response matches join into_iter remove add parse_input from_str new_id normalize code_key post write_all starts_with clean trim normalize_id split count copy open values key save_error limit first take hash insert sort contains destroy reader'.split())
generics=set('load decide patch select bind set update delete save create save_tx insert_tx append event resolve restore lookup current complete create_tx issue release record put persist record_tx submit apply send start list release_tx find read_tx reject duplicate latest replay refresh save_event record_event history request success load_tx commit_once record_request validate_tx check checkout delete_tx lock return_to_warehouse location snapshot sku normalize_input'.split())
@functools.lru_cache(None)
def edges(f):
    if not valid(f):return []
    picked=[]
    txt=clean(f)
    for m in re.finditer(r'(?:(\w+)::)?\b([a-z_]\w*)\s*(?:::\s*<[^()]*>)?\s*\(',txt):
        group,n=m.groups()
        if n in black or n==f.name or n not in dbnames:continue
        opts=[g for g in dbnames[n] if 'trait_impl' not in g.file]
        if not opts:continue
        pos=txt[:m.start()].rstrip()
        if pos.endswith('.') and not pos.endswith(('self.','store.')):continue
        domain=portion(f.file)
        qual=[g for g in opts if group and group not in ('super','self','Self') and group in g.file]
        local=[g for g in opts if g.file==f.file]
        fam=[g for g in opts if portion(g.file)==domain]
        selected=qual or local or fam
        if not selected and n not in generics and ('_' in n or len(n)>10):selected=opts
        if len(selected)>1:
            same=[g for g in selected if Path(g.file).parent==Path(f.file).parent]
            if len(same)==1:selected=same
        if len(selected)==1:
            picked.append(selected[0])
        elif (len(selected)>1 or group or n not in generics):
            ambiguous.add((f.at,n,group or '',join(g.at for g in selected or opts)))
    if 'self.begin(' in txt and 'preparation' in f.file:
        picked.append(H['E:src/db/postgres_preparation_parts/list_responsibilities.rs:286'])
    if f.at=='E:src/db/postgres_production_map/paddon/helpers.rs:90':
        for a in ('management.rs:5','receipts.rs:12'):
            picked.append(H['E:src/db/postgres_production_map/paddon/'+a])
    if f.at=='E:src/db/postgres_qolip/paddons/actions.rs:75':
        picked.append(H['E:src/db/postgres_qolip/paddons.rs:154'])
    return [a for a in dict.fromkeys(picked) if 'canonical_apparatus/cutover' not in a.file]
ambiguous=set()
def graph(start,add={},omit=set()):
    links={};queue=[(g,None) for g in start]
    while queue:
        f,via=queue.pop(0)
        if f in links:continue
        links[f]=via
        queue.extend((g,f) for g in edges(f)+add.get(f,[]) if (f,g) not in omit)
    return links
GLOBAL=defaultdict(list)
for q in rows(TMP/'sql.csv'):
    if q['owner']:continue
    _,p,r=q['site'].split(':')
    line=int(r.split('-')[0])
    if p.endswith('.sql'):name=p.split('/')[-1]
    else:
        names=re.findall(r'(?:const |macro_rules! )(\w+)', '\n'.join(lines(p)[:line]))
        if not names:continue
        name=names[-1]
    GLOBAL[name].append(q)
@functools.lru_cache(None)
def statements(f):
    res=list(dbstat(f))
    for name,candidates in GLOBAL.items():
        if name not in f.body:continue
        if not re.search(r'\b'+re.escape(name)+r'\b',f.body):continue
        for v in candidates:
            p=v['site'].split(':')[1]
            if p==f.file or portion(f.file)==portion(p) or p.endswith('.sql'):res.append(v)
    return res
def access(q):
    for code in q['access'].split(','):
        if code:yield code.split(':')
def data_for(links):
    return [(f,q) for f in links for q in statements(f)]
def briefset(links):
    acc=defaultdict(set)
    for f,q in data_for(links):
        for t,b in access(q):acc[t].add(b)
    return acc
def report(g):
    acc=briefset(g)
    return ','.join(s.removeprefix('mini_') for s in sorted(acc['I']|acc['U']|acc['D']))
def initial():
    for k,v in roots.items():
        g=graph(v)
        print(k,len(g),len(data_for(g)),report(g) or '---')
    table(TMP/'ambiguous.csv',(dict(function=a,call=b,qualifier=c,options=d) for a,b,c,d in sorted(ambiguous)),['function','call','qualifier','options'])
    print(len(ambiguous),'ambiguous edges')
if __name__=='__main__':initial()
