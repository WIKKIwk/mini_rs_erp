"""Lookup utilities for the frozen route, Dart and PostgreSQL inventory."""
from trace import *
@functools.lru_cache(None)
def cache_by(key,col):
    m=defaultdict(list)
    for row in rows(TMP/(key+'.csv')):m[row[col]].append(row)
    return m
def dbstat(f):return cache_by('sql','owner')[f.at]
def apis(i):
    a=RT[i]['path'][11:]
    t=a.replace('admin/production-maps/','')
    tokens=[a,t,a.replace('preparation/',''),a.replace('waste/',''),a.split('/')[-1]]
    r=[]
    for literal,hits in cache_by('api','literal').items():
        path=literal.split('?')[0].split('/v1/mobile/')[-1].lstrip('/')
        if len(path)<3:continue
        if path in tokens and (path==a or len(path)>4):
            for h in hits:
                if '/api/' in h['site'] or path==a:r.append((tokens.index(path),h['owner'],h['site']))
    return sorted(r)
def ui(method,include_tests=False):
    return [(h['owner'],h['site']) for h in cache_by('calls','target')[method] if ('/api/' not in h['site'] and (include_tests or not h['site'].startswith('V:test/')))]
def inspect_api(ids):
    for i in ids:
        r=apis(i)
        out=list(dict.fromkeys(x[1] for x in r if x[0]==r[0][0]))
        print(i,RT[i]['path'].split('/')[-1],','.join(out)[:185])
def dbfn(name,scope=''):
    return [f for f in D.get(name,[]) if db(f) and scope in f.file and isprod(f) and 'trait_impl' not in f.file]
def briefdb(name,scope=''):
    for f in dbfn(name,scope):
        print(brief(f.file),f.start,f.name, 'TX' if 'begin(' in f.body else '',join(x['access'] for x in dbstat(f))[:260],' '.join(calls(f))[:170])
def sel(i):
    return [f for n in calls(request(i),True) for f in D.get(n,[]) if db(f) and isprod(f) and not ('trait_impl' in f.file) and n not in exclude and len(n)>3]
def sqlcats(names):
    for p in sorted(set(x.file for x in E if db(x) and isprod(x) and any(n in x.file for n in names.split()))):
        fs=[f for f in P[p] if 'begin(' in f.body or any(re.search(r'(?:^|,)[IUD]:',t['access']) for t in dbstat(f))]
        if fs:print(brief(p),' '.join(str(f.start)+('!' if 'begin(' in f.body else ':')+f.name for f in fs))
