"""Read-only workbench for tracing audited symbols by name, route number or source."""
from source import *
RT={i:x for i,x in enumerate(rows('operations/router.csv'),1)}
E=data('E');V=data('V')
D=defaultdict(list); P=defaultdict(list); H={}
for f in E+V:
    D[f.name].append(f);P[f.file].append(f);H[f.at]=f
exclude=set('into trim len to_string to_owned ok_or_else ok_or map map_err map_or map_or_else as_ref as_str as_deref is_none is_some is_empty is_some_and is_err is_ok iter into_iter collect cloned clone copied from format json parse_json json_response from_slice to_value as_bytes to_vec unwrap unwrap_or unwrap_or_default unwrap_or_else default eq_ignore_ascii_case Some None Ok Err Result new with_capacity push find join any sort_by sort dedup contains get extend insert replace as_object as_i64 as_u64 as_f64 as_bool as_array and_then filter filter_map flat_map zip chain await max min first last as_slice to_ascii_lowercase to_lowercase to_ascii_uppercase to_uppercase write read load lock acquire as_mut take transpose try_into try_from from_value trim_start_matches error bad_request forbidden internal_error store actor response result header status principal authorize_capability extract_principal queue_action_actor production_map_error now next is_admin fetch_all fetch_optional execute fetch_one query query_as query_scalar bind rows_affected try_get remove fmt sum matches to_json split split_once split_whitespace starts_with strip_prefix format_args route status_code return with_status then ok_or_return move if let for match while String Vec Box Arc'.split())
def request(i):
    return H.get(RT[i]['rust'])
def calls(f,raw=False):
    return list(dict.fromkeys(m[1] for m in re.finditer(r'\b([A-Za-z_]\w*)\s*(?:::\s*<[^()]+>)?\s*\(',f.body) if m[1]!=f.name and (raw or m[1] not in exclude and len(m[1])>2)))
def brief(p):
    for k,v in [('src/db/postgres_production_map/','DB/'),('src/core/production_map/','C/'),('src/http/handlers/admin/production_maps/','H/'),('src/db/postgres_preparation/','PR/'),('src/http/handlers/','h/'),('src/db/postgres_','d/'),('lib/src/core/api/','A/'),('lib/src/features/production/presentation/orders/','UI/'),('lib/src/features/','F/')]:
        if p.startswith(k):return v+p[len(k):]
    return p
def fn(n,scope=''):
    return [f for f in D[n] if scope in f.file]
def out(q,scope='',hide=True):
    for n in q.split():
        for f in fn(n,scope):
            if hide and 'test' in f.file: continue
            print(brief(f.file)+':'+str(f.start),f.name,' '.join(calls(f))[:330])
def desc(seq):
    for i in seq:
        f=request(i)
        if f:
            print(i,f.name.replace('production_map_',''),' '.join(calls(f))[:310])
def view(f,rx='',s=0,e=10000):
    print(f)
    for i,line in enumerate(lines(f.file)[f.start-1:f.end],f.start):
        if s<=i<=e and (not rx or re.search(rx,line)):print(str(i),line.strip())
def findsrc(name,mask='',repo='E',limit=20):
    i=0
    for p in files(repo):
        if mask not in p or not p.endswith(('.dart','.rs','.sql')): continue
        if name not in read(p):continue
        for n,line in enumerate(lines(p),1):
            if name in line:
                f=at(p,n,P[p])
                print(brief(p),n,f.name if f else '?',short(line,90))
                i+=1
                if i>=limit:return
def seq(txt):
    out=[]
    for item in txt.split(','):
        k=item.split('-')
        out.extend(range(int(k[0]),int(k[-1])+1))
    return out
if __name__=='__main__':
    cmd,*args=sys.argv[1:]
    if cmd=='routes':desc(seq(args[0]))
    elif cmd=='find':findsrc(*args)
    elif cmd=='defs':out(*args)
    elif cmd=='fn':
        for f in fn(args[0],args[1] if len(args)>1 else ''):view(f,args[2] if len(args)>2 else '')
    elif cmd=='handler':view(request(int(args[0])),args[1] if len(args)>1 else '')
