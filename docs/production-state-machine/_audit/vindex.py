def endpoints(expr,p='^i:',examples=3,tests=1,skip='',nmax=90):
    rx=re.compile(expr,re.I)
    for k,s in sel(p).items():
        if not rx.search(s) or (skip and re.search(skip,k)):continue
        names=[]
        parts=list(re.finditer(r'\b(?:Future|Stream)(?:<[^;({=]{0,125}?>)?\s+([_a-zA-Z0-9]+)\s*\(',s))
        for m in rx.finditer(s):
            if not re.search(r'["\x27]',s[s.rfind('\n',0,m.start())+1:s.find('\n',m.end())]):continue
            prev=[x for x in parts if x.start()<m.start()]
            name=prev[-1][1] if prev else '?'
            n=s[:m.start()].count('\n')+1
            if (name,n) not in names:names.append((name,n))
        if not names:continue
        print(k)
        for name,n in names[:nmax]:
            print(n,name,s.splitlines()[n-1].strip()[:94])
            if name=='?':continue
            token=name+'('
            for group,cap in [('^[ufv]',examples),('^j:',tests)]:
                if not cap:continue
                found=[]
                for o,w in sel(group).items():
                    if token not in w:continue
                    found.append(o+'@'+','.join(str(i+1) for i,line in enumerate(w.splitlines()) if token in line)[:42])
                    if len(found)>=cap:break
                if found:print('  '+'  '.join(found))
def tags(expr,p='^i:',cap=70):
    q(r'\b(?:Future|Stream)[^(]{1,132}[ (]'+expr+r'\s*\(',p,cap=cap,each=32)
def sites(expr,p='^[ufv]',cap=45):
    for k,s in sel(p).items():
        hits=[str(i) for i,l in enumerate(s.splitlines(),1) if re.search(expr,l,re.I)] if re.search(expr,s,re.I) else []
        if hits:print(k,','.join(hits[:10]));cap-=1
        if not cap:break

def peek(*entries,rx=r"\b(?:await |setState|return [A-Z]|_[pgd][a-z]+\(|_reload\(|refresh|apply|Navigator|[a-z]+\.fromJson)|payload\[|^\s*'\w+':",limit=95,cap=28):
    for f,a,b in entries:
        fs=sel(f)
        if len(fs)>5: print(f,len(fs));continue
        for k,s in fs.items():
            shown=0
            for i,x in enumerate(s.splitlines(),1):
                if (not a or i>=a) and (not b or i<=b) and re.search(rx,x):
                    if not shown:print(k)
                    print(str(i),x.strip()[:limit]);shown+=1
                    if shown>=cap:break
def routes(prefix,p='^i:',max_ex=2):
    for k,s in sel(p).items():
        rows=[]
        for i,l in enumerate(s.splitlines(),1):
            if not re.search(prefix,l):continue
            names=re.findall(r'\b(?:Future|Stream)(?:<[^;({=]{0,180}?>)?\s+([_a-zA-Z0-9]+)\s*\(', '\n'.join(s.splitlines()[:i]))
            n=names[-1] if names else '?'
            ex=[]
            if n!='?':
                for h,t in sel('^[ufv]').items():
                    j=t.find(n)
                    if j!=-1:ex.append(h+'@'+str(t[:j].count('\n')+1))
                    if len(ex)>=max_ex:break
            rows.append(f"{i} {n} {l.split('mobile/')[-1].strip()[-65:]} {' '.join(ex)}")
        if rows:print(k+'\n'+'\n'.join(rows))
