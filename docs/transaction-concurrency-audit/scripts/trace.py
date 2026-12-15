"""Collect candidate call sites, database statements and route bindings, never run business logic.
Resolution is lexical. Only human-selected paths in models are used for final decisions."""
from explore import *
def rank(ns):
    return sorted(ns,key=lambda f:(f.file,f.start))
def isprod(f):
    return f.file.startswith(('src/','lib/')) and not re.search(r'(/tests?/|tests?\.rs|_tests|/test_|/memory_|/training_|/sqlite)',f.file)
def db(f):return f.file.startswith(('src/db/','src/postgres/'))
def app(f):return f.file.startswith(('src/core/','src/http/','src/app.rs','src/store/','src/services/','src/service/'))
def testfile(p):
    return p.startswith(('tests/','test/')) or re.search(r'(^|/)([^/]*_)?tests?(/|\.rs)|/test_|\btests_',p)
letters=r'[A-Za-z_]\w*'
STR=re.compile(r'(?s)r(#+)"(.*?)"\1|"((?:[^"\\]|\\.)*)"')
TABLE=re.compile(r'(?i)\b(INSERT\s+INTO|DELETE\s+FROM|UPDATE|FROM|JOIN|TRUNCATE(?:\s+TABLE)?)\s+(?:ONLY\s+)?(?:public\.)?"?([a-zA-Z_]\w*)"?')
RX=r'(?i)\b(select|update|delete\s+from|insert\s+into|with|truncate)\b'
def tables(s):
    q=re.sub(r'\s+',' ',s)
    for g,t in TABLE.findall(q):
        w=g.upper().split()[0];t=t.lower()
        if t in ['order_stats','set','select','values','lateral','jsonb_array_elements','now','unnest','jsonb_array_elements_text','current_date','skip','of','limit','where','on','unnamed','generate_series','pg_catalog','current_timestamp','extract','returning','excluded','order','case','the','for','null','jsonb_to_recordset','and','do','is','as','true','false','to']:continue
        if not (t.startswith(('mini_','rps_','gscale_','production_','qolip_','preparation_','warehouse_','app_','order_','waste_','raw_material_','worker_','sys_')) or t in ddl_names()):continue
        op={'INSERT':'I','UPDATE':'U','DELETE':'D','TRUNCATE':'D','FROM':'R','JOIN':'R'}[w]
        yield op,t
        if w=='INSERT' and re.search(r'(?i)ON CONFLICT.{0,230}?DO UPDATE',q):yield 'U',t
@functools.lru_cache(None)
def ddl_names():
    return {name.lower() for p in files('E') if p.startswith('migrations/') for name in re.findall(r'(?i)\bCREATE\s+TABLE\s+(?:IF NOT EXISTS\s+)?(?:public\.)?"?(\w+)',read(p))}
def extract_sql():
    for p in files('E'):
        if not p.startswith(('src/','crates/')) or not p.endswith(('.rs','.sql')) or testfile(p):continue
        s=read(p)
        for idx,t in ([(0,s)] if p.endswith('.sql') else ((m.start(),m[2] or m[3]) for m in STR.finditer(s))):
            if not t or not re.search(RX,t):continue
            action=list(dict.fromkeys(tables(t)))
            if not action and not re.search(r'pg_(?:try_)?advisory|SET (?:LOCAL|TRANSACTION)|LOCK TABLE|(?:INSERT INTO|DELETE FROM|UPDATE) \{table\}|SELECT (?:public\.)?mini_\w+\(|pg_notify\(|nextval\(|setval\(',t,re.I):continue
            n=ln(s,idx); f=at(p,n,P[p]); where=f.at if f else ''
            q=' '.join(t.replace('\\\n',' ').split())
            marks=join(re.findall(r'(?i)\b(?:FOR\s+(?:(?:NO KEY )?UPDATE|(?:KEY )?SHARE)|pg_(?:try_)?advisory\w+|SKIP LOCKED|NOWAIT|ON CONFLICT|DO NOTHING|DO UPDATE|RETURNING|LOCK TABLE)\b',q),',')
            yield dict(site=loc(p,n,n+t.count('\n')),owner=where,fn=f.name if f else '',access=','.join(a+':'+b for a,b in action),flags=marks,statement=q)
def dart_links():
    for p in files('V'):
        if not p.endswith('.dart') or not ('lib/' in p or 'test/' in p):continue
        source=read(p)
        for n,line in enumerate(lines(p),1):
            if line.lstrip().startswith('//'):continue
            for m in re.finditer(r'\b([A-Za-z_]\w*)\s*(?:<[^()]*>)?\s*(?:\(|(?=[,);]))',line):
                name=m[1]
                if name in exclude or name not in D or len(name)<3:continue
                owner=at(p,n,P[p])
                if (not owner or owner.name!=name) and ('(' in m[0] or (m.start()>0 and line[m.start()-1]=='.')):
                    yield dict(target=name,site=loc(p,n),owner=owner.name if owner else '',parent=owner.at if owner else '',code=line.strip()[:190])
def api_literals():
    for f in V:
        if not f.file.startswith('lib/'):continue
        for i,line in enumerate(lines(f.file)[f.start-1:f.end],f.start):
            for m in re.finditer(r"""['"]([^'" ]{3,})['"]""",line):
                path=m[1]
                if not ('/' in path or '-' in path or 'api/' in f.file):continue
                if not re.search(r'[a-z-]',path):continue
                yield dict(literal=path,site=loc(f.file,i),owner=f.name,parent=f.at)
def analyze():
    TMP.mkdir(exist_ok=True)
    table(TMP/'sql.csv',extract_sql())
    table(TMP/'calls.csv',dart_links())
    table(TMP/'api.csv',api_literals())
    print('SQL strings, Dart candidates, literals',*[len(rows(TMP/(x+'.csv'))) for x in ['sql','calls','api']])
if __name__=='__main__':
    analyze()
