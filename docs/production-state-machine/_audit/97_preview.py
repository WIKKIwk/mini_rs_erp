# Files used only to index authored rows during review.
md('_audit/paths', '\n'.join(f"{x['key']}  {' '.join(st['name'] for st in states.values() if st['entity']==x['id'])}  |  {' '.join(st['name'] for st in events.values() if st['entity']==x['id'])}" for x in entities.values()))
md('_audit/flow_index','\n'.join(k[5:].lower().replace('-','_')+' '+', '.join(row['id'][6:].lower() for row in events.values() if k in row['flow']) for k in sorted(set(k for row in events.values() for k in row['flow']))))
md('_audit/aliases','\n'.join(f"{k[4:].lower().replace('-','_')} = {r['locations'][0]['path']} ({','.join(s['symbol'][:32] for s in r['locations'])})" for k,r in refs.items()))
md('_audit/test_index','\n'.join(f"{k[5:].lower().replace('-','_')} {t['location']['path']}:{t['location']['line']} {t['claim']}" for k,t in tests.items()))
md('_audit/events','\n'.join(r['id'][6:].lower()+' '+r['trigger']+' '+','.join(k[4:].lower().replace('-','_') for k in r['evidence']) for r in events.values()))
dump('models/production.checkpoint.json',{**{n:list(globals()[n].values()) for n in 'entities states facets roles guards events rows invs tests refs flows questions issues specs sequences unusual reversals'.split()},'links':links,'pairs':pairs})
