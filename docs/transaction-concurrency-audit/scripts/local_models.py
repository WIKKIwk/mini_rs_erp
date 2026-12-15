"""Finite counterexamples. No SQL engine, no material data, no services or network."""
from evidence import *
def schedules(a,b):
    if not a or not b:
        yield a+b
        return
    for s in schedules(a[1:],b):yield a[:1]+s
    for s in schedules(a,b[1:]):yield b[:1]+s
def snippets():
    cases={
        'src/http/handlers/admin/production_maps/raw_materials.rs':['if order_id.trim().is_empty() { return Ok(None); }'],
        'src/core/rps_batch/service.rs':['lifecycle_lock.clone().read_owned()', 'batch.prints.iter().any(|entry| entry.epc == response.epc)'],
        'src/db/postgres_gscale_receipt_store.rs':['ON CONFLICT (barcode) DO UPDATE SET',"status = 'draft',","WHERE name = $1 AND status = 'draft'"],
        'src/db/postgres_gscale_receipt.rs':['WHERE mini_raw_material_stock.status <> \'deleted\'', 'idempotency_key: format!("receipt_posted:{}"'],
        'src/db/postgres_raw_material_events.rs':['ON CONFLICT (idempotency_key) DO NOTHING','fetch_optional(&mut **tx)'],
        'src/db/postgres_rps_batch.rs':['ON CONFLICT (owner_key) DO UPDATE SET','payload_json = excluded.payload_json'],
        'src/store/role_store.rs':['state.assignments.insert(', 'save(&self.path, &state).await'],
        'src/db/postgres_production_map/queue/helpers.rs':['current_state.trim() != event.from_state.as_str()']}
    for p,patterns in cases.items():
        for pattern in patterns:assert pattern in read(p),(p,pattern)
    return sum(map(len,cases.values()))
def epc(schedule,a,b):
    # Both already read absent receipt and stock. No order assignment, no prior issue,
    # no other transactions. Atomic steps include their own durable commit.
    qty={'A':a,'B':b}
    draft=receipt=stock=event=batch=None
    outcome={}
    for action in schedule:
        who,step=action
        if step=='D':
            draft=receipt=qty[who] # autocommit, even when a peer already submitted
        elif step=='S':
            if draft is None:
                outcome[who]='no draft'
                continue
            stock=draft
            if event is None:event=stock
            draft=None
            outcome[who]='ok'
        elif step=='P' and outcome[who]=='ok':
            if batch is None:batch=qty[who] # response job, first EPC retained
    ok=all(v=='ok' for v in outcome.values())
    return dict(order=' '.join(schedule),net_a=a,net_b=b,response_a=outcome['A'],response_b=outcome['B'],
                receipt=receipt,stock=stock,first_event=event,first_batch_print=batch,both_ok=ok,
                different_totals=ok and len({receipt,stock,event,batch})>1)
def downtime():
    assert 'id: \'\',' in lines('lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart')[324]
    assert 'body: jsonEncode(downtime.toJson())' in read('lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart')
    assert 'format!("apparatus-downtime:{}", unix_seconds())' in read('src/core/production_map/capacity/service.rs')
    assert 'ON CONFLICT (id) DO UPDATE SET' in read('src/db/postgres_production_map/capacity/helpers.rs')
    cases=[]
    for order in ('AB','BA'):
        for ids in [('t','t'),('t','t+1'),('key1','key2')]:
            for intent in ('two','repeat'):
                state={}
                for who in order:
                    i='AB'.index(who)
                    state[ids[i]]='M1' if intent=='repeat' or i==0 else 'M2'
                expected=2 if intent=='two' else 1
                cases.append(dict(model_id='SIM-DT-%03d'%(len(cases)+1),intent=intent,order=order,id_a=ids[0],id_b=ids[1],
                    apparatuses=','.join(sorted(state.values())),expected_count=expected,count=len(state),match=len(state)==expected,**commit()))
    assert all(not r['match'] for r in cases if r['intent']=='two' and r['id_a']==r['id_b'])
    assert all(not r['match'] for r in cases if r['intent']=='repeat' and r['id_a']!=r['id_b'])
    table('models/downtime.csv',cases)
    print('offline downtime ID/UPSERT examples',len(cases))
def build():
    downtime()
    print('pinned fragment checks',snippets())
    traces=[]
    for a,b in ((10,12),(10,10)):
        result=[epc(s,a,b) for s in schedules(['AD','AS','AP'],['BD','BS','BP'])]
        assert len(result)==20
        winners=sum(x['both_ok'] for x in result)
        wrong=sum(x['different_totals'] for x in result)
        print('same EPC',a,b,'both accepted',winners,'differing totals',wrong)
        assert (wrong==winners if a!=b else wrong==0) and winners>0
        traces+=result
    checked=epc('AD AS AP BD BS BP'.split(),10,12)
    assert [checked[k] for k in ('receipt','stock','first_event','first_batch_print')]==[12,12,10,10]
    table('models/epc-interleavings.csv',(dict(model_id='SIM-EPC-%03d'%i,**v,erp_commit=REV['E']) for i,v in enumerate(traces,1)))
    # Mutating the loaded map before an unsuccessful save leaves a different next read.
    disk={'W':'M1'};ram=dict(disk);ram['W']='M2'
    assert disk['W']!=ram['W']
    # Unconditional snapshot replacement by two independent owners of a local mutex.
    base={'revision':4,'tare':1,'prints':()}
    update=dict(base,revision=5,tare=2)
    other=dict(base,prints=('E1',))
    assert other['revision']<update['revision'] and not update['prints']
    # A pure from_state guard rejects a second pending transition, not an ABA.
    def guarded(current,expected):return current==expected
    assert not guarded('in_progress','pending') and guarded('pending','pending')
    # Two serialized queue writers produce different results by capacity, distinct orders.
    for slots,expected in [(1,['A']),(2,['A','B'])]:
        running=[]
        for order in ['A','B']:
            if len(set(running))<slots:running.append(order)
        assert running==expected
    # The real queue guard additionally rejects a peer change under the apparatus lock.
    states={}
    first=dict(states);second=dict(states)
    assert first==states
    states['A']='in_progress'
    assert second!=states
    print('offline only. role, snapshot, state and slot condition assertions passed')
if __name__=='__main__':build()
