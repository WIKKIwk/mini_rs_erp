"""Reviewed UI schedules plus a pure transition model of response delivery order."""
from network import *
def build():
    items=[]
    for r in model('mobile.psv'):
        code=r['code']
        ks=r['operations'].split()
        assert set(ks)<=ops.keys()
        assert not list(errors(r['source'])),(code,list(errors(r['source'])))
        items.append(dict(client_case=key('MOB',code),title=r['title'],operations=listops(r['operations']),
            roles=docs(tx[k]['actors'] for k in ks),status=r['status'],severity=r['severity'],confidence=r['confidence'],
            given=r['given'],barrier=r['barrier'],timeline=' → '.join('T'+str(i)+' '+s for i,s in enumerate(r['steps'].split('~'),1)),
            expected=r['expected'],possible_actual=r['actual'],controls=r['control'],source=expand(r['source']),
            proposal=r['proposal'],regression=r['regression'],gap_id=key('GAP-MOB',code),**commit()))
    assert len(set(r['client_case'] for r in items))==len(items)
    table('mobile-concurrency/scenarios.csv',items)
    print(len(items),'client schedules',Counter(x['status'] for x in items))
    write('mobile-concurrency/cases.md','# Mobil holatlar\n\n[Matritsa](scenarios.csv) · [Tekshiruv tartibi](README.md)\n\n'+'\n\n'.join(
        f"## {x['client_case']} · {x['title']}\n\n{x['status']} · {x['operations']}\n\n{x['given']}\n\n**To‘xtatish nuqtasi.** {x['barrier']}\n\n{x['timeline']}\n\n**Kutish.** {x['expected']}\n\n**Kod yo‘li.** {x['possible_actual']}\n\n"+" · ".join('`'+s+'`' for s in x['source'].split()) for x in items))
    # Only predicates exercised below. The assertions are a drift alarm, not a Dart unit test.
    a=read('lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart')
    load=a[a.index('  Future<void> _load('):a.index('  void _applySelectedProfile')]
    assert '_snapshot = results[0]' in load and 'if (!mounted) return;' in load and 'generation' not in load.lower()
    assert 'incomingRevision < lastAppliedRevision' in read('lib/src/features/production/logic/order_sync.dart')
    gs=read('lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart')
    assert 'requestId != _rpsBatchStateRequestId' in gs and 'generation != _rpsBatchGeneration' in gs
    data=[]
    for delivery in itertools.permutations([1,2]):
        for owner in ['CAP-READ','QUEUE-READ','RPS-GET']:
            # Both calls already started. Same epoch E and actor. Both responses valid, screen mounted.
            accepted=[];last=0
            for response in delivery:
                if owner=='QUEUE-READ' and response<last:continue
                if owner=='RPS-GET' and response!=2:continue
                last=response;accepted.append(response)
            data.append(dict(model_id=f'ORDER-{len(data)+1:02}',scenario=key('MOB',owner),
                delivery=','.join(map(str,delivery)),applied=','.join(map(str,accepted)),
                final_revision=last,stale=last!=2,scope='PREDICATE_MODEL',commit=REV['V']))
    assert [(r['scenario'],r['delivery']) for r in data if r['stale']]==[(key('MOB','CAP-READ'),'2,1')]
    table('models/response-order.csv',data)
    print(len(data),'predicate-only executions')
if __name__=='__main__':build()
