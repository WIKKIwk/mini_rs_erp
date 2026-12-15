# Anchors are literal API declarations or line ranges in each pinned checkout.
VORDER='u:presentation/orders/'
VWORK=VORDER+'worker/'
VAPI='i:admin/mobile_api_'
VTEST='j:admin_production_map_'
VPREP='f:preparation/'
def vanchors(key,*entries):
    locs=[]
    for entry in entries:
        f,*lines=entry
        if f.startswith('wo:'): f=VWORK+f[3:]
        elif f.startswith('or:'):f=VORDER+f[3:]
        elif f.startswith('ad:'):f=VAPI+f[3:]
        elif f.startswith('pr:'):f=VPREP+f[3:]
        for line in lines:
            loc=location(f,*(line if isinstance(line,tuple) else (line,)))
            assert loc['repo']=='V2'
            locs.append(loc)
    assert locs
    return put(refs,'REF-'+uid(key),locations=locs)
def vtest(short,path,caselist,kind='widget'):
    for entry in caselist:
        if isinstance(entry,int):num=entry;name=short+str(num);claim=''
        else:
            num,name,*val=entry
            claim=val[0] if val else ''
        f=('j:'+path) if not path.startswith('j:') else path
        if not claim:
            lines,_=srcfile(*globals()['path'](f))
            line=num-1
            while line>0 and not re.search(r'\b(?:testWidgets|test|testGoldens)\s*\(',lines[line]):line-=1
            title=' '.join(x.strip() for x in lines[line:line+4])
            match=re.search(r'test\w*\s*\(\s*([\'"])(.+?)\1\s*,',title)
            claim=match[2] if match else title[:135]
        tst(name,f,num,claim,kind)
def vpart(short,name,caselist):
    vtest(short,'admin_production_map_'+name+'_test_part',caselist)
vroutefiles={s:body for s,body in cachedfiles('ERP').items() if s.startswith(('src/http/router/mobile','src/http/handlers/waste','src/http/handlers/preparation','src/http/handlers/admin/mold'))}
def route_anchor(route):
    locations=[]
    for path_,body in vroutefiles.items():
        for i,line in enumerate(body.splitlines(),1):
            if '"'+route+'"' in line:locations.append(location('e:'+path_,i))
    return locations
def par(k,verb,endpoint,ui,req,server,reply,after,evidence,tests='',grade='MATCH',limit=''):
    routes=[]
    if endpoint:
        for brief in split(endpoint):
            if brief.startswith('/'): actual=brief
            elif brief.startswith('#'): actual='/v1/mobile/admin/production-maps/'+brief[1:]
            elif brief.startswith('!'):actual='/v1/mobile/admin/'+brief[1:]
            else:actual='/v1/mobile/'+brief
            if actual not in routes:routes.append(actual)
        locs=[x for path_ in routes for x in route_anchor(path_)]
        if locs:
            put(refs,'REF-ROUTE-'+uid(k),locations=locs)
            evidence+=' route_'+k
        for path_ in routes:
            if not route_anchor(path_):print('Check route',k,path_)
    flow(k,verb,' · '.join(routes) or '—',ui,req,server,reply,after,evidence,grade,tests,limit)
    flows['FLOW-'+uid(k)]['routes']=routes
