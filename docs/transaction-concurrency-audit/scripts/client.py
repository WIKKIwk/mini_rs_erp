"""Lexical audit of write callers and API methods. Signals, never negative proof."""
from network import *
indicators={
 'same_screen':r'busy|inflight|_saving|_writing|_submitting|_loading|_processing|_opening|_printing|_sending|_editing|_confirming|_locked|_saving|_creating|_deleting|_actionsBlocked',
 'disabled':r'onPressed|absorbing:|enabled:|onChanged:',
 'debounce_throttle':r'debounc|throttl|Timer\(|Timer\.periodic|delayed\(',
 'order_guard':r'generation|revision|epoch|\.scope\b|fingerprint|requestId|operationId|_version|_current\b|Scope\(|sameSession',
 'dispose_guard':r'\bmounted\b|\bdispose\(|\.cancel\(|contextCurrent\(',
 'concurrent':r'unawaited\(|Future\.wait|Future\.any|Completer|\.then\(|\.whenComplete\(',
 'write_key':r'request_?id|idempoten|client_?operation|mutation_?id|token:|expected_',
 'recovery':r'pending|prefs|SharedPreferences|\.retain\(|\.acknowledge\(|\breplay\b|restore',
 'readback':r'reload|refresh|reconcile|_load\(|refetch|onChanged\(',
 'error':r'\bcatch\b|on \w*Exception\b|onError|uncertain|unconfirmed|finally',
 'transport':r'_sendAuthorized|_sendStreamedAuthorized|_sendMultipartAuthorized|_post\(|_put\(|_patch\(|_delete\(|_get\(|timeout\(|retry|abortTrigger',
}
def build():
    fs=data('V')
    idx={f.at:f for f in fs}
    sites=defaultdict(list)
    for f in fs:sites[f.file].append(f)
    ui=defaultdict(list)
    for x in rows('operations/ui.csv'):ui[slug(x['operation_id'])].append(x)
    rr=[];nr=0
    compiled={k:re.compile(p,re.I) for k,p in indicators.items()}
    for k,p in paths.items():
        candidates=[]
        for q in ui[k]:
            file,n=codelex(q['call'])
            owner=idx.get(q['definition'])
            outer=[f for f in sites[file] if f.start<=n<=f.end and not f.name.startswith('_testMode')]
            if outer and (not owner or (owner.name in {'current','contextCurrent','send','submit'} and len(outer)>1)):
                owner=min(outer,key=lambda f:f.start)
            candidates.append(('UI',owner,q['call']))
        for s in parts(p['api']):
            if '@V:' in s:
                site=s.split('@')[-1]
                candidates.append(('API',idx.get(site),site))
        for layer,f,site in candidates:
            marks={h:[] for h in compiled}
            if f:
                for n,line in enumerate(f.body.splitlines(),f.start):
                    if line.lstrip().startswith('//'):continue
                    for h,pat in compiled.items():
                        if pat.search(line):marks[h].append(str(n))
            else:nr+=1
            rr.append(dict(client_id=f'V2-{len(rr)+1:04}',operation_id=op(k),layer=layer,site=site,
               function=f.name if f else 'UNKNOWN',bounds=f.ref if f else 'UNKNOWN',
               **{h:','.join(v) for h,v in marks.items()},recovery_path='PHASES' if k in loss else 'SERVER_REPLAY',
               commit=REV['V']))
    table('mobile-concurrency/entrypoints.csv',rr)
    print('signals',len(rr),Counter(r['layer'] for r in rr),'unbound',nr)
    for layer in ['UI','API']:
        sub=[r for r in rr if r['layer']==layer]
        print(layer,'operations',len({r['operation_id'] for r in sub}),'unique sites',len({r['site'] for r in sub}),{h:len({r['site'] for r in sub if r[h]}) for h in compiled})
if __name__=='__main__':build()
