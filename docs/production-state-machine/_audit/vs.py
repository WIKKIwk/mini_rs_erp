# Transient source index for the pinned mobile tree. Never committed.
import os, re, json,gzip,subprocess,sys,hashlib
from pathlib import Path
audit=Path(__file__).resolve().parent
cache=audit/'dart.json.gz'
rev='1fb0c64400c50f84320098a62c555aba03ee728c'
assert Path.cwd().name=='accord_mobile_v2'
if not cache.exists():
    names=subprocess.check_output(['git','ls-tree','-r','--name-only',rev,'--','lib','test']).decode().splitlines()
    names=[s for s in names if s.endswith('.dart')]
    files={}
    proc=subprocess.Popen(['git','cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
    for path in names:
        proc.stdin.write((rev+':'+path+'\n').encode());proc.stdin.flush()
        header=proc.stdout.readline()
        n=int(header.split()[-1]); raw=proc.stdout.read(n)
        assert len(raw)==n and proc.stdout.read(1)==b'\n'
        files[path]=raw.decode()
    proc.stdin.close(); assert proc.wait()==0
    with gzip.open(cache,'xt',encoding='utf-8',compresslevel=1) as out: json.dump(files,out,ensure_ascii=False)
else:
    with gzip.open(cache,'rt',encoding='utf-8') as f:files=json.load(f)
def short(n):
    for p,v in [('lib/src/core/api/','i:'),('lib/src/features/production/','u:'),('lib/src/features/','f:'),('lib/src/core/models/','m:'),('test/','j:'),('lib/','v:')]:
        if n.startswith(p):return v+n[len(p):-5]
byname={short(k):v for k,v in files.items()}
def sel(p):
    if p in byname:return {p:byname[p]}
    return {k:v for k,v in byname.items() if re.search(p,k,re.I)}
def q(expr,p='^[^j]',cap=75,each=16,limit=150,i=True):
    rx=re.compile(expr,re.I if i else 0)
    n=0
    for k,s in sel(p).items():
        if not rx.search(s):continue
        cnt=0
        for l,b in enumerate(s.splitlines(),1):
            if rx.search(b):
                if not cnt:print(k)
                print(str(l),b.strip()[:limit]);cnt+=1;n+=1
                if n>=cap:return
                if cnt>=each:break
def filelist(expr='',p='^[^j]',cap=80):
    rx=re.compile(expr,re.I)
    print('\n'.join([k for k,s in sel(p).items() if rx.search(s)][:cap]))
def lines(p,*ranges,keep='',limit=190):
    fs=sel(p)
    if len(fs)>8: print('ambiguous',len(fs));return
    for k,s in fs.items():
        print(k)
        for l,line in enumerate(s.splitlines(),1):
            if ranges and not any((l==a if isinstance(a,int) else a[0]<=l<=a[1]) for a in ranges):continue
            if keep and not re.search(keep,line,re.I):continue
            if line.strip():print(l,line.strip()[:limit])
def tests(expr='',p='^j:',cap=60):
    n=0
    for k,s in sel(p).items():
        if not k.startswith('j:'):continue
        for m in re.finditer(r'\b(?:test|testWidgets|testGoldens)\s*\(\s*([\x22\x27])(.+?)\1',s):
            if re.search(expr,m[2],re.I):
                print(k,s[:m.start()].count('\n')+1,m[2][:130]);n+=1
                if n>=cap:return
exec(sys.stdin.read())
