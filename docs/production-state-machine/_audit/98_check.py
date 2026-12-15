# Cross-reference linter while building the model
def check_progress():
    for d,fieldlist in [(refs,'evidence'),(tests,'tests partial_tests'),(entities,'related entities'),(guards,'guards'),(flows,'flow')]:
        bad=collections.defaultdict(list)
        for arr in [entities,states,facets,events,roles,guards,rows,invs,issues,questions,flows,sequences,unusual,specs,reversals]:
            for x in arr.values():
                for field in fieldlist.split():
                    keys=x.get(field,[])
                    if isinstance(keys,dict):keys=[i for v in keys.values() for i in v]
                    for key in keys:
                        if key not in d:bad[key].append(x['id'])
        if bad:
            print('Missing',fieldlist,len(bad))
            print(' '.join(k.split('-',1)[1] for k in sorted(bad)) if d in [entities,flows] else {k:v[:2] for k,v in bad.items()})
check_progress()
