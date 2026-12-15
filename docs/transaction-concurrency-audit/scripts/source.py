"""Read static evidence only. Python 3.9+. Call with -B. Paths are repository relative."""
import bisect, csv, functools, hashlib, itertools, json, os, re, subprocess, sys
from collections import Counter,defaultdict
from pathlib import Path
from dataclasses import dataclass
AUDIT=Path(__file__).resolve().parents[1]
ERP=AUDIT.parents[1]
V2=ERP.parent/'accord_mobile_v2'
ROOT={'E':ERP,'V':V2}
REV={'E':'a4c946315f2d6e396b963132516a84e81c87dc68','V':'23d3404308e5d666e50a5a6733ccb436229fb366'}
TMP=AUDIT/'scripts/.work'
def shell(repo,*cmd):
    return subprocess.check_output(cmd,cwd=ROOT[repo],env=dict(os.environ,GIT_OPTIONAL_LOCKS='0'),text=True)
@functools.lru_cache(None)
def files(repo):
    roots=('src','tests','crates','migrations','Cargo.toml','Cargo.lock') if repo=='E' else ('lib','test','pubspec.yaml')
    return sorted(p for p in shell(repo,'git','ls-tree','-r','--name-only','-z',REV[repo],'--',*roots).split('\0') if p and p.endswith(('.rs','.sql','.dart','.toml','.yaml','.lock')))
@functools.lru_cache(None)
def changed(repo):
    return set(shell(repo,'git','diff','--no-renames','--name-only','-z',REV[repo],'--','src','tests','crates','migrations','lib','test','Cargo.toml','Cargo.lock','pubspec.yaml').split('\0'))
@functools.lru_cache(None)
def read(p):
    repo='V' if p.endswith('.dart') else 'E'
    if p in changed(repo):return shell(repo,'git','show',REV[repo]+':'+p)
    return (ROOT[repo]/p).read_text()
@functools.lru_cache(None)
def lines(p): return read(p).splitlines()
def loc(file,line,end=None):
    return ('V' if file.endswith('.dart') else 'E')+':'+file+':'+str(line)+('-'+str(end) if end and end>line else '')
def write(p,s):
    file=AUDIT/p
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(s.rstrip()+'\n')
def table(p,items,fields=None):
    items=list(items)
    file=AUDIT/p
    file.parent.mkdir(parents=True, exist_ok=True)
    with file.open('w',newline='') as f:
        w=csv.DictWriter(f,fields or list(items[0]),lineterminator='\n')
        w.writeheader()
        w.writerows(items)
def rows(p):
    with (AUDIT/p).open(newline='') as f:return list(csv.DictReader(f))
def parts(text):return [s.strip() for s in text.split('|') if s.strip()]
def join(items,sep=' | '):return sep.join(dict.fromkeys(str(s) for s in items if s))
def ln(s,idx):return s.count('\n',0,idx)+1
def short(s,n=120):return ' '.join(s.split())[:n]
@dataclass(frozen=True)
class Fn:
    file:str
    start:int
    end:int
    name:str
    @property
    def ref(self):return loc(self.file,self.start,self.end)
    @property
    def at(self):return loc(self.file,self.start)
    @property
    def body(self):return '\n'.join(lines(self.file)[self.start-1:self.end])
    def __str__(self):return f'{self.file}:{self.start} {self.name}'
def definitions(p):
    rust=p.endswith('.rs')
    # Indentation-aware bounds for Rust impl/macro fragments and Dart extension files.
    rx=r'^([ \t]*)(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern)\s+)*fn\s+([\w]+)\b' if rust else r'^([ \t]*)(?:static +)?(?:(?:FutureOr|Future|Stream|void|dynamic|bool|String|int|double|Widget|List|Set|Map|[A-Z]\w*)(?:<.*?>)?\??\s+)([_a-zA-Z][\w]*)\s*(?:<[^()]*>)?\('
    pat=re.compile(rx)
    source=lines(p)
    decl=[(m[2],i,len(m[1])) for i,line in enumerate(source) if (m:=pat.search(line))]
    if not rust:
        for i,line in enumerate(source[:-1]):
            if re.fullmatch(r'\s*(?:static\s+)?(?:Future(?:Or)?|Stream|List|Map|Set)<[^;=]+>\??\s*',line):
                m=re.match(r'\s*(\w+)\(',source[i+1])
                if m:decl.append((m[1],i,len(line)-len(line.lstrip())))
        for m in re.finditer(r'(?m)^([ \t]*)Future<\s*\n\s*\(\{[^}]+\}\)>\s+(\w+)\(',read(p)):
            decl.append((m[2],ln(read(p),m.start())-1,len(m[1])))
        decl=sorted(set(decl),key=lambda x:x[1])
    for j,(name,i,space) in enumerate(decl):
        bound=next((ix for n,ix,d in decl[j+1:] if d<=space),len(source))
        end=bound
        prefix=' '*space+'}'
        for k in range(i,bound):
            s=source[k]
            if (k>i and s.rstrip() in (prefix,prefix+',',prefix+';')) or (k==i and '{' in s and s.rstrip().endswith('}')):
                end=k+1;break
            if (k==i and re.search(r'(?:=>.*|[)])\s*;(?:\s*//.*)?$',s)):end=k+1;break
        yield Fn(p,i+1,end,name)
def funcs(repo):
    return [f for p in files(repo) if p.endswith(('.rs','.dart')) for f in definitions(p)]
def cache():
    TMP.mkdir(exist_ok=True)
    for r in ROOT:
        table(TMP/(r+'.csv'),(vars(f) for f in funcs(r)))
def data(repo):
    return [Fn(x['file'],int(x['start']),int(x['end']),x['name']) for x in rows(TMP/(repo+'.csv'))]
def at(p,n,ff):
    return max((f for f in ff if f.file==p and f.start<=n<=f.end),key=lambda f:f.start,default=None)
def routes(handlers):
    # Split at .route( to retain method chaining. Any method is disambiguated in the handler.
    rx=re.compile(r'\.route\(\s*"([^"]+)"\s*,')
    for path in files('E'):
        if not (path.startswith('src/http/router/mobile') or path=='src/http/handlers/waste.rs'):continue
        txt=read(path)
        for match in rx.finditer(txt):
            url=match[1]
            section=txt[match.end():].split('.route(',1)[0].split('.layer(',1)[0].split('\n}',1)[0]
            for m in re.finditer(r'\b(get|put|patch|post|delete|any)\(\s*((?:\w+::)*\w+)\b',section):
                route_fn=m[2]
                name=route_fn.split('::')[-1]
                target='waste' if path.endswith('waste.rs') else 'rezka_master' if path.endswith('rezka_master.rs') else route_fn.replace('crate::http::handlers::','').split('::')[0]
                if target=='admin' and 'production_maps::' in route_fn:target='production_maps'
                options=[f for f in handlers.get(name,[]) if (target in f.file or name==target) and 'test' not in f.file]
                if route_fn=='admin::workers':options=[f for f in options if f.file.endswith('/workers.rs')]
                if len(options)>1:
                    specific=[f for f in options if re.search(r'/'+target+r'(?:/|\w*\.rs)',f.file) and ('pub ' in f.body[:35] or target=='waste')]
                    if len(specific)==1:options=specific
                if not options:options=[f for f in handlers.get(name,[]) if 'test' not in f.file]
                fn=options[0] if len(options)==1 else None
                detected=join(re.findall(r'Method::(GET|DELETE|POST|PUT|PATCH)',fn.body),'/') if fn else ''
                yield dict(path=url,route_method=m[1].upper(),handler=route_fn,method_hints=detected,route=loc(path,ln(txt,match.start())),rust=fn.at if fn else join(x.at for x in options),matches=len(options),revision=REV['E'])
def route_inventory():
    handlers=defaultdict(list)
    for f in data('E'):
        if 'src/http/handlers/' in f.file:handlers[f.name].append(f)
    records=list(routes(handlers))
    table('operations/router.csv',[dict(route_id=i,**r) for i,r in enumerate(records,1)])
    print('routes',len(records),Counter(r['matches'] for r in records))
if __name__=='__main__':
    cache()
    route_inventory()
