"""Index DDL declarations and lock sites, never open a connection or execute SQL."""
from boundaries import *
def migrations():
    reg='src/db/postgres_parts/part_01.rs'
    names=re.findall(r'migration!\("(.+?)"\)',read(reg))
    assert names and len(names)==len(set(names))
    result=['migrations/postgres/'+f+'.sql' for f in names]
    assert sorted(result)==[p for p in files('E') if p.startswith('migrations/postgres/') and p.endswith('.sql')]
    return result
def splitddl(text):
    # Ignore comments, quoted literals and procedural blocks when splitting statements.
    pieces=re.compile(r"(?s)--[^\n]*|/\*.*?\*/|'(?:''|[^'])*'|\"(?:\"\"|[^\"])*\"|(\$(?:\w+)?\$).*?\1|;")
    a=0
    for t in pieces.finditer(text):
        if t[0]==';':
            txt=text[a:t.start()]
            pure=re.sub(r'(?m)^\s*--[^\n]*','',txt).strip()
            if pure:
                num=ln(text,a+txt.index(pure.splitlines()[0]))
                yield num,' '.join(pure.split())
            a=t.end()
def event_id(p,n):return 'DDL-'+Path(p).name[:4]+'-'+str(n)
def ddl():
    rx=r'^(?:(?:CREATE|ALTER|DROP)\s+(?:(?:OR REPLACE|UNIQUE|UNLOGGED|CONSTRAINT)\s+)?(?:INDEX|SEQUENCE|VIEW|TABLE|TRIGGER|FUNCTION))\s+(?:(?:IF NOT EXISTS|IF EXISTS|ONLY)\s+)?(?:public\.)?"?(\w+)'
    result=[];curr={}
    for p in migrations():
        for n,s in splitddl(read(p)):
            m=re.search(rx,s,re.I)
            if not m:continue
            command=m[0].upper().split()
            cls=next(w for w in command if w in ['TABLE','INDEX','SEQUENCE','VIEW','FUNCTION','TRIGGER'])
            item=m[1];entity=item
            if cls in ('INDEX','TRIGGER'):
                target=re.search(r'(?i)\bON (?:ONLY )?(?:public\.)?"?(mini_\w+)',s)
                entity=target[1] if target else ''
            key=(cls,item)
            if command[0]=='DROP' and key in curr:
                old=curr.pop(key);entity=old['relation']
                old['later_drop']=loc(p,n)
            if not (item.startswith('mini_') or entity.startswith('mini_') or 'mini_' in item):continue
            tag=join(re.findall(r'(?i)\b(?:PRIMARY KEY|UNIQUE|REFERENCES|FOREIGN KEY|EXCLUDE|CHECK|NOT NULL|DEFERRABLE|NOT VALID|VALIDATE CONSTRAINT|DROP CONSTRAINT|ADD CONSTRAINT|CASCADE|TRIGGER)\b',s),',')
            row=dict(ddl_id=event_id(p,n),relation=entity,object=item,action=command[0],kind=cls,tags=tag,site=loc(p,n),sql=s,later_drop='',commit=REV['E'])
            if command[0]=='CREATE':curr[key]=row
            result.append(row)
    return result
def locks():
    for k,x in ops.items():
        fs=opgraph(x)
        for f,q in active_sql(x):
            kinds=lock_kinds(q)
            if not kinds and 'ON CONFLICT' not in q['flags'] and not re.search(r'\b(?:UPDATE|DELETE FROM)\b',q['statement']):continue
            yield dict(operation=x['id'],sql_id=stmtid(q),function=ev(f),access=q['access'],control=join(kinds) or 'DML / UNIQUE',predicate=q['flags'],site=q['site'],commit=REV['E'])
def pg_build():
    dd=ddl()
    table('postgresql/ddl.csv',dd)
    table('postgresql/registry.csv',(dict(migration=Path(p).stem,source=loc(p,1),sha256=hashlib.sha256(read(p).encode()).hexdigest(),commit=REV['E']) for p in migrations()))
    by_table=defaultdict(list)
    for d in dd:
        if d['kind']=='FUNCTION':continue
        if d['kind']=='INDEX' and 'UNIQUE' not in d['tags'] and not d['later_drop']:continue
        if d['relation']:by_table[d['relation']].append(d['ddl_id'])
    touched={t for x in ops.values() for ts in get_tables(x).values() for t in ts}
    table('postgresql/relations.csv',(dict(relation=b,history=join(by_table[b],','),commit=REV['E']) for b in sorted(touched)))
    table('locking/sites.csv',locks())
    notes=[]
    for p in files('E'):
        if not p.endswith('.rs') or testfile(p) or 'training' in p:continue
        for i,l in enumerate(lines(p),1):
            if re.search(r'\b(?:40P01|40001|55P03)\b|SET TRANSACTION ISOLATION|default_transaction_isolation|SET LOCAL lock_timeout',l,re.I):
                f=at(p,i,P[p])
                notes.append(dict(site=loc(p,i),function=f.name if f else '',line=l.strip(),commit=REV['E']))
    table('postgresql/isolation-retry.csv',notes)
    print(len(migrations()),'migrations',len(dd),'statements',len(touched),'relations',len(notes),'isolation/timeout sites',sorted(touched-set(d['relation'] for d in dd)))
if __name__=='__main__':pg_build()
