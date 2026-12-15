# Working compilation helpers. All claims authored against the pinned tree.
import re, json, csv, os, glob, sys, collections, itertools, hashlib, subprocess
from pathlib import Path
from functools import lru_cache
OUT=Path(__file__).resolve().parents[1]
ERP=OUT.parents[1]
V2=ERP.parent/'accord_mobile_v2'
REV={'ERP':'0003235af4b9e2707efc8d616ae77167cc4dbecd','V2':'1fb0c64400c50f84320098a62c555aba03ee728c'}
EXTRA={'ERP':'8f1db4490ef62a9dd2ceff5ccb17351d8719073b','V2':'5487c38bc36dc87939d5d933c29f602477584c51'}
def whichrev(repo,sub):
    if (repo=='ERP' and (sub.startswith('src/core/production_map/tests/cross_role/') or sub=='src/http/admin_route_tests/queue_progress/cross_role.rs' or (sub.startswith('tests/') and sub.endswith(('/cross_role.rs','/cross_role_db.rs','/cut_handoff.rs'))))) or (repo=='V2' and (sub.startswith('test/cross_role/') or sub=='test/admin_production_map_cross_role_test_part.dart')):
        return EXTRA[repo]
    return REV[repo]
C='src/core/production_map/'
P='src/db/postgres_production_map/'
H='src/http/handlers/admin/production_maps/'
F='lib/src/features/'
BASE={'c':C, 's':C+'progress_session/', 'p':P,'h':H,'q':C+'queue/','r':'src/http/router/mobile/',
'd':'src/db/postgres_preparation/','k':'src/core/preparation_parts/','b':'src/db/','a':'src/http/handlers/',
't':'tests/','l':'src/core/','g':'migrations/postgres/','z':'docs/','e':'','u':F+'production/',
'f':F,'i':'lib/src/core/api/','m':'lib/src/core/models/','v':'lib/','j':'test/'}
def split(s):
    if isinstance(s,str): return s.split()
    return list(s)
def uid(s): return s.upper().replace('_','-')
def pref(p,s): return [p+uid(x) for x in split(s)]
def uniq(xs): return list(dict.fromkeys(xs))
def put(d,k,**vals):
    if k in d: raise ValueError(('Duplicate',k))
    d[k]={'id':k,**vals}
    return k
SQLINDEX={f.name.split("_")[0]:f for f in (ERP/BASE["g"]).glob("*.sql")}
@lru_cache(None)
def path(s):
    k,p=s.split(':',1)
    repo='V2' if k in 'ufimvj' else 'ERP'
    sub=BASE[k]+p
    if k=='g' and p.isdigit():
        sub=SQLINDEX[p.zfill(4)].relative_to(ERP).as_posix()
    if '.' not in Path(sub).name: sub+=('.dart' if repo=='V2' else '.rs')
    return repo,sub
@lru_cache(None)
def batch_reader(repo):
    import atexit
    proc=subprocess.Popen(['git','cat-file','--batch'],cwd=ERP if repo=='ERP' else V2,stdin=subprocess.PIPE,stdout=subprocess.PIPE)
    def close():
        proc.stdin.close()
        proc.wait()
        proc.stdout.close()
    atexit.register(close)
    return proc
@lru_cache(None)
def cachedfiles(repo):
    import gzip
    source=Path(__file__).parent/('erp.json.gz' if repo=='ERP' else 'dart.json.gz')
    if not source.exists():return {}
    with gzip.open(source,'rt',encoding='utf-8') as stream:return json.load(stream)
@lru_cache(None)
def srcfile(repo,sub):
    cache=cachedfiles(repo)
    if sub in cache and whichrev(repo,sub)==REV[repo]:
        b=cache[sub].encode()
        return cache[sub].splitlines(), hashlib.sha256(b).hexdigest()
    # Run each repository read in its own checkout.
    root=ERP if repo=='ERP' else V2
    proc = batch_reader(repo)
    proc.stdin.write((whichrev(repo,sub)+":"+sub+"\n").encode())
    proc.stdin.flush()
    header=proc.stdout.readline().decode().strip()
    if " blob " not in header:raise ValueError((repo,sub,header))
    n=int(header.split()[-1])
    b=proc.stdout.read(n)
    assert proc.stdout.read(1)==b"\n" and len(b)==n
    return b.decode().splitlines(),hashlib.sha256(b).hexdigest()
refs={};tests={};roles={};entities={};states={};events={};guards={};rows={};invs={};flows={};sequences={};issues={};questions={};specs={};pairs=[];notes={};reversals={};links=[];unusual={}
def location(s,anchor,stop=None):
    repo,sub=path(s)
    lines,sha=srcfile(repo,sub)
    if isinstance(anchor,int): start=anchor
    else:
        pat=(re.compile(anchor[1:]) if anchor[0]=='~' else
             re.compile(r'\b(?:fn|enum|struct|trait|mod|type|class|extension|const)\s+'+re.escape(anchor)+r'\b') if repo=='ERP' and sub.endswith('.rs') else re.compile(re.escape(anchor)))
        hits=[i for i,x in enumerate(lines,1) if pat.search(x)]
        if not hits:raise ValueError((s,anchor))
        start=hits[0]
    assert 0<start<=len(lines),(s,start,len(lines))
    if not stop:stop=start
    if stop<start or stop>len(lines):raise ValueError((s,stop,len(lines)))
    symbol=''
    if sub.endswith('.rs'):
        for j in range(start-1,-1,-1):
            m=re.search(r'\b(?:fn|enum|struct|trait|mod|type|const)\s+(\w+)',lines[j])
            if m:
                symbol=m.group(1);break
    if not symbol: symbol=lines[start-1].strip()[:110] or (str(anchor) if not isinstance(anchor,int) else sub.split('/')[-1])
    return dict(repo=repo,path=sub,line=start,end=stop,symbol=symbol,commit=whichrev(repo,sub),sha256=sha)
def ref(key,s,*selectors):
    locs=[]
    for selector in selectors:
        locs.append(location(s,*(selector if isinstance(selector,tuple) else (selector,))))
    assert locs
    return put(refs,'REF-'+uid(key),locations=locs)
def many(s,**kv):
    for key,anchor in kv.items():ref(key,s,*(anchor if isinstance(anchor,list) else [anchor]))
def ev(s):return pref('REF-',s)
def tc(s):return pref('TEST-',s)
def gs(s):return pref('GUARD-',s)
def tst(key,s,n,claim,kind='domain'):
    loc=location(s,n)
    lines,_=srcfile(loc['repo'],loc['path'])
    i=loc['line']-1
    if loc['repo']=='ERP':
        while i>=0 and not re.search(r'\bfn \w+',lines[i]):i-=1
        if i<0:raise ValueError((key,s,n))
        assert any('test' in x for x in lines[max(0,i-6):i+1]),(key,lines[i-5:i+1])
        loc['line']=i+1
        loc['end']=next((j+1 for j in range(i+1,len(lines)) if lines[j].rstrip()==lines[i][:len(lines[i])-len(lines[i].lstrip())]+'}'),i+1)
        if any('ignore' in x for x in lines[max(0,i-6):i]): kind='ignored-'+kind
    else:
        while i>=0 and not re.search(r'\b(?:testWidgets|test|testGoldens)\s*\(',lines[i]):i-=1
        if i<0:raise ValueError((key,s,n))
        loc['line']=loc['end']=i+1
        loc['symbol']=' '.join(x.strip() for x in lines[i:i+3]).strip()[:150].split('() async')[0]
    put(tests,'TEST-'+uid(key),location=loc,claim=claim,kind=kind,result='NOT_RUN')
def role(k,actor,permission,owner,machine,material,refs):
    put(roles,'SCOPE-'+uid(k),actor=actor,permission=permission,owner=owner,machine=machine,material=material,evidence=ev(refs))
def ent(k,name,identity,storage,meaning,refs,lifecycle,related='',expect='UNKNOWN'):
    put(entities,'ENTITY-'+uid(k),key=k,name=name,identity=identity,storage=storage,meaning=meaning,evidence=ev(refs),lifecycle=lifecycle,related=pref('ENTITY-',related),business_expectation=expect)
def stid(e,s):return 'STATE-'+uid(e)+'-'+uid(s)
def state(e,s,rule,refs='',kind='stored',confidence='IMPLEMENTED',terminal=''):
    en=entities['ENTITY-'+uid(e)]
    put(states,stid(e,s),entity=en['id'],name=s,predicate=rule,kind=kind,confidence=confidence,terminal=terminal,evidence=ev(refs) or en['evidence'])
def sts(e,lines,refs='',kind='stored'):
    for line in lines.strip().splitlines():
        first,*data=line.strip().split('|')
        s,rule=first.split(' ',1)
        state(e,s,rule,(data+[''])[0] or refs,(data+['',''])[1] or kind,(data+['','',''])[2] or 'IMPLEMENTED',(data+['','','',''])[3])
def guard(key,rule,refs,fail='',tests='',level='IMPLEMENTED'):
    put(guards,'GUARD-'+uid(key),rule=rule,evidence=ev(refs),failure=fail or 'Rad. Asosiy yozuv qo‘llanmaydi.',tests=tc(tests),confidence=level)
def tid(e,s,a,variant=''):
    return 'TRANS-'+uid(e)+'-'+uid(s)+'-'+uid(a)+('-'+uid(variant) if variant else '')
def diagnostic(c):
    return {'D':'DENIED','?':'UNKNOWN','-':'NOT_APPLICABLE','A':'ALLOWED','C':'CONDITIONAL','!':'CONFLICT'}[c]
def action(e,a,mapping,trigger,scope,pre,guards_,refs,change,related='',add='',upd='',delete='',hist='',journal='',side='',back='',flow='',other='?',deny='',material='',machine='',owner='',reverse=False,expect='UNKNOWN',replay='',level='IMPLEMENTED'):
    """space-separated from>to, from>D, from>?, from>-, from>to:variant, from>A/to ..."""
    en='ENTITY-'+uid(e)
    scopeid='SCOPE-'+uid(scope)
    assert scopeid in roles,scopeid
    keys=[x['name'] for x in states.values() if x['entity']==en]
    event='EVENT-'+uid(e)+'-'+uid(a)
    put(events,event,entity=en,name=a,trigger=trigger,scope=scopeid,flow=pref('FLOW-',flow),evidence=ev(refs),
        is_reverse=reverse,replay=replay,business_expectation=expect)
    specs=[]
    for token in split(mapping):
        left,right=token.split('>')
        for s in (keys if left=='*' else left.split(',')):
            assert s in keys,(e,a,s)
            target,_,variant=right.partition(':')
            code,target=(target,'') if target in ['D','?','-','!'] else (target.split('/') if '/' in target else ('C' if guards_ else 'A',target))
            if target=='=':target=s
            specs.append((s,code,target,variant))
    for s in keys:
        if s not in [r[0] for r in specs]:specs.append((s,other,'',''))
    for s,code,t,variant in specs:
        assert not t or t in keys,(e,a,t)
        pos=bool(t)
        reason=deny if code=='D' else {'-':'Ushbu holat amal obyekti emas.','?':'Bu kombinatsiyaga yetarli dalil yo‘q.','!':'Dalillar bir-biriga zid.'}.get(code,'')
        if code=='D' and not deny:raise ValueError((e,a,'denial requires evidence'))
        if not t and code=='D':t=s
        empty='Asosiy mutatsiya bajarilmaydi.' if code=='D' else '—' if code=='-' else 'UNKNOWN'
        put(rows,tid(e,s,a,variant),entity=en,event=event,current=stid(e,s),target=stid(e,t) if t else None,variant=variant,
            verdict=diagnostic(code),confidence={'?':'UNKNOWN','!':'CONFLICT'}.get(code,level),precondition=pre if pos else reason,
            guards=gs(guards_),evidence=ev(refs),related=pref('ENTITY-',related),
            database=change if pos else empty,created=(add or '—') if pos else empty,updated=(upd or '—') if pos else empty,
            deleted=(delete or '—') if pos else empty,history=(hist or '—') if pos else empty,journal=(journal or '—') if pos else empty,
            side_effects=(side or '—') if pos else empty,reversal=(back or 'Alohida teskari amal aniqlanmadi.') if pos else empty,
            material=material or roles[scopeid]['material'],machine=machine or roles[scopeid]['machine'],owner=owner or roles[scopeid]['owner'],
            tests={},expected=expect)
def findrows(tok):
    e,ss,a,*variant=tok.split('.')
    for s in ss.split(','):
        if s=='*':
            yield from [r for r in rows.values() if r['event']=='EVENT-'+uid(e)+'-'+uid(a) and r['verdict'] in ('CONDITIONAL','ALLOWED')]
        else:
            yield rows[tid(e,s,a,*variant)]
CATS={'v':'valid','n':'invalid','g':'guard','r':'reverse','d':'repeated','s':'sequence','x':'cross_entity','h':'history','b':'regression','u':'ui','a':'api'}
def cover(targets,**evidence):
    for tok in split(targets):
        for row in findrows(tok):
            for kinds,tt in evidence.items():
                for k in kinds:
                    cat=CATS[k]
                    row['tests'][cat]=uniq(row['tests'].get(cat,[])+tc(tt))
def pair(test,chain):
    ids=[]
    for t in split(chain):
        x,=findrows(t)
        ids.append(x['id'])
    for l,r in zip(ids,ids[1:]):
        assert rows[l]['target']==rows[r]['current'],(l,r)
        pairs.append(dict(first=l,second=r,tests=tc(test)))
def inv(k,rule,entities_,targets,enforced,gap,refs,tests,missing,confidence='IMPLEMENTED',expect='UNKNOWN'):
    tr=uniq([r['id'] for t in split(targets) for r in findrows(t)])
    put(invs,'INV-'+uid(k),rule=rule,entities=pref('ENTITY-',entities_),transitions=tr,enforced=enforced,risk=gap,evidence=ev(refs),tests=tc(tests),missing=missing,confidence=confidence,business_expectation=expect)
def flow(key,method,endpoint,ui,request,erp,response,next_,refs,assessment='MATCH',tests='',limit=''):
    put(flows,'FLOW-'+uid(key),method=method,endpoint=endpoint,ui=ui,request=request,erp=erp,response=response,after=next_,evidence=ev(refs),assessment=assessment,tests=tc(tests),limit=limit)
def seq(k,name,steps,rule,preserve,after,refs,tests='',level='IMPLEMENTED',gap='',cycle=False,boundary=False):
    tr=[x['id'] for t in split(steps) for x in findrows(t)]
    put(sequences,'SEQ-'+uid(k),name=name,transitions=tr,outcome=rule,preserved=preserve,next=after,evidence=ev(refs),tests=tc(tests),confidence=level,gap=gap,cycle=cycle,boundary=boundary)
def finding(k,severity,title,chain,actual,expected,risk,refs,tests='',level='CONFLICT',rollback=False):
    put(issues,'FIND-'+uid(k),priority=severity,title=title,scenario=chain,actual=actual,expected=expected,risk=risk,evidence=ev(refs),tests=tc(tests),confidence=level,rollback=rollback)
def question(k,q,why,refs):
    put(questions,'ASK-'+uid(k),question=q,impact=why,evidence=ev(refs))
def spec(k,given,when,then,targets,refs,priority='P1'):
    put(specs,'QA-'+uid(k),priority=priority,given=given,when=when,then=then,transitions=[x['id'] for t in split(targets) for x in findrows(t)],evidence=ev(refs))
def rev(k,original,restore,retain,downstream,repeat,refs,tests=''):
    put(reversals,'REV-'+uid(k),original=original,restores=restore,retained=retain,after_use=downstream,repeat=repeat,evidence=ev(refs),tests=tc(tests))
def anomaly(k,kind,scenario,decision,escape,refs,tests='',level='IMPLEMENTED'):
    put(unusual,'CHECK-'+uid(k),kind=kind,scenario=scenario,analysis=decision,exit=escape,evidence=ev(refs),tests=tc(tests),confidence=level)
def link(src,dest,trigger,effect,refs,tests='',level='IMPLEMENTED'):
    links.append(dict(source='ENTITY-'+uid(src),target='ENTITY-'+uid(dest),trigger=trigger,effect=effect,evidence=ev(refs),tests=tc(tests),confidence=level))
def dump(file,obj):
    (OUT/file).write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n')
def md(file,text):
    (OUT/file).write_text(text.strip()+'\n')
def runfiles():
    for f in sorted(Path(__file__).parent.glob('[0-9]*.py')):
        exec(compile(f.read_text(),str(f),'exec'),globals())
if __name__=='__main__':
    runfiles()
    for name in 'entities states events guards rows invs refs tests flows sequences issues specs'.split():
        print(name,len(globals()[name]))
