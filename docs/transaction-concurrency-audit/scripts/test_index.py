"""Pinned declarative test census. A declaration is counted once, even when parametrized."""
from evidence import *
@dataclass
class Case:
    p:str
    start:int
    end:int
    name:str
    kind:str
    ignore:bool
    @property
    def site(self):return loc(self.p,self.start,self.end)
    @property
    def body(self):return '\n'.join(lines(self.p)[self.start-1:self.end])
    @property
    def repo(self):return self.site[0]
    @property
    def whole(self):return read(self.p)
    @property
    def test_id(self):return 'TEST-'+self.repo+'-'+hashlib.sha256(self.site.encode()).hexdigest()[:10].upper()
def rust(p):
    attr=re.compile(r'(?m)^([ \t]*)#\[((?:tokio::)?test)\b[^\n]*\]')
    lookup={f.start:f for f in definitions(p)}
    txt=read(p)
    for mark in attr.finditer(txt):
        tail=txt[mark.end():mark.end()+640]
        decl=re.search(r'\bfn\s+(\w+)',tail)
        assert decl,p
        start=ln(txt,mark.start())
        row=ln(txt,mark.end()+decl.start())
        f=lookup[row]
        assert f.name==decl[1] and f.end>=row
        start_gate=txt[:mark.start()].rstrip().splitlines()[-1:] or ['']
        ignore=bool(re.search(r'#\[ignore\b',start_gate[0]+tail[:decl.start()]))
        yield Case(p,start,f.end,f.name,mark[2],ignore)
def dart(p):
    txt=read(p)
    starts=re.compile(r'(?m)^([ \t]*)(testWidgets|test)\s*\(')
    scanner=re.compile(r"""(?s)//[^\n]*|/\*.*?\*/|r?'''(?:.*?)'''|r?\"\"\"(?:.*?)\"\"\"|'(?:\\.|[^'\\])*'|"(?:\\.|[^"\\])*"|\(|\)""")
    for m in starts.finditer(txt):
        level=1;pos=m.end()
        for t in scanner.finditer(txt,m.end()):
            if t[0]=='(':level+=1
            if t[0]==')':level-=1
            pos=t.end()
            if level==0:break
        assert level==0,(p,ln(txt,m.start()))
        raw=txt[m.end():pos]
        title=re.split(r",\s*\([^)]{0,150}\)\s*(?:async\s*)?(?:\{|=>)",raw,1)
        name=short(title[0] if len(title)>1 else raw.split(',',1)[0],280).strip()
        if name and name[0] in ('"',"'") and name.endswith(name[0]):name=name[1:-1]
        yield Case(p,ln(txt,m.start()),ln(txt,pos),name,m[2],bool(re.search(r'\bskip\s*:(?!\s*false\b)',txt[m.end():pos])))
def census():
    for repo in 'EV':
        for p in files(repo):
            if repo=='E' and p.endswith('.rs'):yield from rust(p)
            if repo=='V' and p.endswith('.dart') and p.startswith('test/'):yield from dart(p)
def tags(v):
    b=v.body
    terms={
        'PG_ENV':r'\b[A-Z_]*DATABASE_URL\b','PG':r'PgPool|Postgres|postgres::|sqlx::|PgConnection',
        'SQLITE':r'[sS][qQ][Ll]ite|rusqlite','FAKE':r'Memory\w*Store|InMemory|MockClient|TestMode|[Ff]ake[A-Z_]',
        'PAR':r'(?<!\.)\b(?:try_)?join!\s*\(|\b(?:try_)?join_all\(|\b(?:tokio|task|thread|std::thread)::spawn\(|\bBarrier::new\(|\bFuture.wait\(|\bJoinSet::|(?:^|\s)\w+\.spawn\(',
        'GATE':r'Barrier::|Semaphore::|Notify::|oneshot::|channel\(|notified\(|Completer[<(]|Completer\.sync',
        'ABORT':r'rollback|rolls?_back|aborted|inject|fail_after|partial.write|failure_after|after.commit|before.commit|rolled_back|fault_|fail_next',
        'REPEAT':r'idempot|duplicate|already|replay|retry|same_request|repeated|request_id|requestId|Idempot|dedup|twice',
        'TIME':r'timeout|timed.out|TimeoutException|response.lost|lost.response|disconnect|unreachable',
        'SERIAL':r'40001|40P01|deadlock|serialization.fail|serializable|repeatable.read',
        'LOCK':r'FOR (?:UPDATE|SHARE)|pg_advisory|lock_timeout|pg_blocking_pids|pg_locks',
        'RESPONSE':r'pending|stale|out.of.order|double.tap|two.taps|earlier|late.response|delayed',
        'ASSERT':r'assert(?:_eq|_ne|_matches)?!|\bexpect(?:Later)?\(|unwrap_err\(|expect_err\('}
    return [k for k,v in terms.items() if re.search(v,b,re.I|re.M)]
def db_hint(v):
    chunk=v.whole
    return join((t for t,rx in [('PG_ENV',r'[A-Z_]*DATABASE_URL'),('PG',r'PgPool|Postgres|sqlx::'),
        ('SQLITE',r'sqlite|Sqlite|rusqlite'),('MEMORY',r'Memory\w*Store|InMemory'),('VERIFICATION',r'feature\s*=\s*"verification"'),
        ('MOCK',r'MockClient|MockHttp|TestMode|Fake[A-Z]|Fake_|_Fake') ] if re.search(rx,chunk)),',')
def load_cases():
    recs=rows('test-coverage/declarations.csv')
    return {r['ref']:Case(r['file'],int(r['start']),int(r['end']),r['name'],r['kind'],r['ignore_or_skip_signal']=='YES') for r in recs}
def build():
    cases=list(census());idx=Counter();data=[];hint={}
    for c in cases:
        idx[c.repo]+=1
        if c.p not in hint:hint[c.p]=db_hint(c)
        data.append(dict(ref=f'{c.repo}{idx[c.repo]}',test_id=c.test_id,repo=c.repo,file=c.p,start=c.start,end=c.end,
            name=c.name,kind=c.kind,ignore_or_skip_signal='YES' if c.ignore else 'NO',signals=join(tags(c),','),
            file_hints=hint[c.p],site=c.site,commit=REV[c.repo]))
    assert len(data)==len({r['test_id'] for r in data})
    table('test-coverage/declarations.csv',data)
    print(idx,Counter(c.kind for c in cases),Counter(c.repo for c in cases if c.ignore),max(c.end-c.start for c in cases))
if __name__=='__main__':build()
