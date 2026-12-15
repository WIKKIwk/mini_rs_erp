"""Identify transport and business tokens at explicit UI, endpoint, service and storage sites."""
from evidence import *
rx=re.compile(r'(?i)\b\w*(?:idem(?:poten\w*)?|request_?id|mutation_?id|client_?(?:id|key|ref|token)|operation_?(?:key|id)|command_?(?:id|key)|submission_?id|expected_?\w+|replay|dedup\w*|return_?token|reprint_?id|resume_?id|checkout_?id|revision|fingerprint|token|unique_?key|retry|duplicate|uuid)\w*\b')
def build():
    idx=def_index()
    helpers=defaultdict(set)
    for h in rows('operations/helpers.csv'):
        for flow in h['flows'].split(','):helpers[flow].add(h['callee'].split('@')[-1])
    calls=defaultdict(set)
    for e in rows(TMP/'calls.csv'):
        if e['site'].startswith('V:lib/'):calls[e['site']].add(e["parent"])
    entries=defaultdict(set)
    for k,p in paths.items():
        seen=set()
        for col in ['flutter','api','handler','service_source','storage','helper']:
            for t in (sorted(helpers[p['flow']]) if col=='helper' else [v.split('@')[-1] for v in parts(p[col])]):
                for site in (sorted(calls[t]) if col=='flutter' else [t]):
                    if site not in idx or site in seen:continue
                    seen.add(site)
                    f=idx[site]
                    for n,line in enumerate(f.body.splitlines(),f.start):
                        terms=join([m[0] for m in rx.finditer(line)],',')
                        if not terms or line.lstrip().startswith('//'):continue
                        entries[col,loc(f.file,n),f.name,terms,short(line,240)].add(op(k))
    items=[dict(anchor_id='ANCHOR-'+hashlib.sha256((c+s+n).encode()).hexdigest()[:10].upper(),layer=c,site=s,function=n,terms=t,
        code=code,operations=refids(sorted(operations)),commit=REV[s[0]]) for (c,s,n,t,code),operations in sorted(entries.items())]
    assert len(set(v['anchor_id'] for v in items))==len(items)
    table('idempotency/keys.csv',items)
    print(Counter(v['layer'] for v in items))
if __name__=='__main__':build()
