"""Error-injection design. Never execute the operation, connect or edit application files."""
from network import *
units=as_map('transactions/units.csv','unit_id')
faults=model('faults.psv')
effect_risk={
    'ASSIGN':'Access xaritasi RAM va diskda turlicha','ROLE':'Permission xaritasi RAM va diskda turlicha',
    'REZKA-ASSIGN':'Rezka assignment RAM va diskda turlicha',
    'START':'Start saqlanib hisoblash rejasi qoladi','RAW-UNLINK':'Assignment yo‘q, qo‘shimcha jurnal kam',
    'STOCK-PRINT':'Chop logi yozilmasligi mumkin','ALERT':'Oldingi DM yoki bo‘sh suhbat qoladi',
    'MAP-ORDER':'Fallbackda karta va template ajraladi','EARLY':'Boshqaruv va ayrim queue qadamlari qoladi',
    'ORDER-FREEZE':'Boshqaruv va ayrim holdlar saqlangan','ORDER-THAW':'Bir queue tiklangan, global control eski',
    'WORKER-OFF':'Session, guruh, rol va worker holati farqlanadi','PREP-LOGIN':'Profil yangilangan, sessiya bekori tugamagan',
    'SCALE-PRINT':'Chop, draft va stock farq qilishi mumkin',
    'BATCH-PRINT':'Chop, draft, stock va batch ajralishi mumkin','BATCH-CONFIRM':'Client chop, stock va batch ajralishi mumkin',
    'CALC-MATERIAL':'Katalog obyekti materialdan oldin saqlangan','LINK-CHECK':'Oldingi ariza allaqachon terminal'}
assert set(effect_risk)=={k for k,t in tx.items() if t['classification'] in {'FILE_STATE','SPLIT_POSSIBLE','BEST_EFFORT'}}
by_flow=defaultdict(lambda:defaultdict(set))
for edge in rows('operations/helpers.csv'):
    if edge['caller']!='ENTRY':
        for fl in edge['flows'].split(','):
            by_flow[fl][edge['caller']].add(edge['callee'])
def unit_map(k):
    t=tx[k];r=dict(zip(parts(t['functions']),parts(t['storage_units'])))
    assert len(r)==len(parts(t['functions']))==len(parts(t['storage_units']))
    return r
def owners(k):
    store=defaultdict(list)
    for root,unit in unit_map(k).items():
        todo=[root];seen=set()
        while todo:
            f=todo.pop()
            if f in seen:continue
            seen.add(f)
            store[f].append(unit)
            todo.extend(by_flow[ops[k]['flow']][f.split('@')[-1]])
    return store
shared=defaultdict(set)
for r in rows('transactions/shared-sql.csv'):shared[r['operation_id'],r['sql_id']].add(r['unit_id'])
edges=defaultdict(list)
for r in rows('operations/operation-sql.csv'):edges[slug(r['operation'])].append(r)
def affected(k):return [r for r in faults if k in r['operations'].split()]
def case_id(r):return key('FAULT',r['code'])
def case_rec(r):
    ks=r['operations'].split()
    assert set(ks)<=ops.keys()
    assert not list(errors(r['source'])),(r['code'],list(errors(r['source'])))
    return dict(case_id=case_id(r),title=r['title'],operations=listops(r['operations']),tx_ids=refids(tx[k]['tx_id'] for k in ks),
        roles=docs(tx[k]['actors'] for k in ks),status=r['status'],severity=r['severity'],confidence=r['confidence'],lab=r['lab'],
        given=r['given'],barrier=r['barrier'],timeline=' → '.join('T'+str(i)+' '+s for i,s in enumerate(r['steps'].split('~'),1)),
        expected=r['expected'],possible_actual=r['actual'],protections=r['control'],recovery=docs(replay[k]['recover'] for k in ks),
        source=expand(r['source']),storage=docs(paths[k]['storage'] for k in ks),sql_map='operations/operation-sql.csv via operations',
        proposal=r['proposal'],regression=r['regression'],gap_id=key('GAP','FAULT-'+r['code']),**commit())

def points(k):
    t,p,z=tx[k],paths[k],replay[k]
    leads=owners(k)
    uns=unit_map(k)
    matches=affected(k)
    spill=effect_risk.get(k,'Avvalgi mustaqil ishlar va tashqi ta’sirlar')
    def row(tag,phase,stop,site,remains,undo,visible,attempt,uid='',qs=(),obj='',fn='',kind='CONDITIONAL'):
        return dict(fail_id=key('FAIL',k+'-'+tag),operation_id=op(k),tx_id=t['tx_id'],phase=phase,unit_id=uid,
            step=stop,fixture=kind,source=site,function=fn or (units[uid]['function'] if uid else p['handler'].split('@')[0]),
            sql_ids=refids(qs),object_or_risk=obj or spill,persists=remains,rolled_back=undo,visible=visible,
            retry=attempt,reconcile=z['recover'],replay_id=key('IDEMP',k),specific_cases=refids(case_id(s) for s in matches),
            **commit())
    ui=loss.get(k)
    notice=ui['visible'] if ui else 'Client UNKNOWN. Natijani yangi o‘qishdan tasdiqla'
    old='Bu bosqichdan yangi asosiy yozuv yo‘q'
    prior='Oldingi mustaqil natija bo‘lsa qoladi' if k in effect_risk else 'Avvalgi tasdiqlangan holat. nextval yoki tashqi ta’sir mustasno'
    unchanged='Asosiy saqlash hali boshlanmagan'
    check='Qabul qilinmagan bo‘lsa xatoni tuzatib, joriy holatni yangila'
    after=risk[z['class']]+'. '+z['same']
    lookup='Natijani aniqlamay qayta yozmang'
    ack='Ilova tasdiq ko‘rmasligi mumkin. '+notice
    for tag,step in [('INPUT','Noto‘g‘ri maydon, ID, body yoki metod'),('ACCESS','Vakolat yoki scope mos emas')]:
        yield row(tag,tag,step,p['handler'],old,unchanged,'Kirishda rad etilishini tekshir',check,obj=t['validation_before'],kind='GUARD_BEFORE_WRITE')
    yield row('PRE','STATE','O‘zgarishdan oldingi biznes sharti yoki o‘qish rad',p['service_source'] or p['handler'],old,unchanged,
              'Rad yoki store error. Eski snapshot bilan davom etma',check,obj=t['validation_before'],kind='BEFORE_FIRST_MUTATION')
    outside=[e['sql_id'] for e in edges[k] if e['boundary']=='OUTSIDE']
    if outside:
        yield row('POOL','POOL','Saqlashdan alohida o‘qish xatosi',docs(sql[i]['site'] for i in outside),
            'Bajarilgan commit va ajratilgan raqam qolishi mumkin','Alohida SELECT avvalgi commitni qaytarmaydi','Err yoki tasdiqsiz',lookup,
            qs=outside,fn=docs(sql[i]['function'] for i in outside))
    for j,(f,uid) in enumerate(uns.items(),1):
        u=units[uid];md=u['mode']
        src=u['source']
        def at(tag,*args,**kwargs):
            return row('U'+str(j)+'-'+tag,tag,*args,uid=uid,**kwargs)
        if md in ('JSON','SESSION'):
            memory=md=='JSON'
            yield at(md,'temp write yoki rename xato' if memory else 'Principal store o‘chirishdan oldin Err',src,
                'Map shu jarayonda yangi, fayl eski' if memory else 'Sessiya qoladi, oldingi PG commit bo‘lsa saqlanadi',
                'Bu tashqi amal SQL rollbackka kirmaydi','Store xatosi',lookup)
            continue
        read_edges=[];w=[]
        for e in edges[k]:
            if e['boundary']=='OUTSIDE':continue
            owner=shared[op(k),e['sql_id']] if len(uns)>1 else leads[e['via']]
            assert owner,(k,e,owner)
            if uid not in owner:continue
            if re.search('[IUD]',e['mode']):w.append(e)
            else:read_edges.append(e['sql_id'])
        muted=(k=='START' and j==2 or k=='RAW-UNLINK' and j>1 or k=='STOCK-PRINT' or k=='SCALE-PRINT')
        err='Asosiy javob OK bo‘lishi ham mumkin, qo‘shimcha yozuvni tekshir' if muted else 'Err tarqalsa tasdiq yo‘q, saqlangan bosqichni o‘qi'
        undo='Ayni ochiq TXning shu urinishdagi DMLi' if md=='PG' else 'Shu DML bajarilmaydi'
        again=lookup if k in effect_risk else 'Bekor tasdiqlansa asl kalit va yangi precondition bilan to‘liq urinish'
        if md=='PG':
            yield at('BEGIN','Connection yoki begin xato',u['begin'],prior,'Bu TX ochilmadi',err,again)
        if read_edges:
            yield at('READ','Yetib boriladigan SELECT, guard, lock yoki nazorat SQLdan har safar bittasida Err',src,prior,
                'Ochiq bo‘lsa joriy TX bekor. Pool yoki oldingi commit alohida',err,again,qs=read_edges,obj=t['inside'])
        if not w:
            yield at('CALL','SQL DMLi alohida ajratilmagan saqlashda Err',src,prior,undo,err,again,obj=t['inside'])
        for e in w:
            q=sql[e['sql_id']]
            effects=','.join(x for x in e['access'].split(',') if x[:1] in {'I','D','U'})
            yield row('U'+str(j)+'-'+q['sql_id'],'DML',effects+' SQL xatosi',q['site'],prior,undo,err,again,uid,[q['sql_id']],
                spill if k in effect_risk else effects,q['function'],'REACHED_SQL_ONLY')
        yield at('ABORT','Tasdiqlangan DB abort. 40001 va 40P01 ni alohida ber',u['commit'] if md=='PG' else u['begin'],
            prior,undo,err,again+'. '+locks[k]['retry'])
        yield at('UNKNOWN','COMMIT yoki mustaqil statement natijasini yo‘lda uz',u['commit'] if md=='PG' else u['begin'],
            'Avvalgi bosqichlar va ehtimol joriy yozuv','Tasdiqsiz, rollback deb belgilama',err,lookup)
        if u['after_read']!='—':
            yield at('RELOAD','Muvaffaqiyatli saqlashdan keyingi o‘qishda xato',u['after_read'],'Commit saqlandi','Yo‘q',err,after)
    done='Oldin muvaffaqiyatli yakunlangan bosqichlar qoladi'
    yield row('EFFECT','EFFECT','Tegishli xabar, chop, o‘qish yoki keyingi bosqich bajarilmadi',p['handler'],
        done,'Commit bo‘lgan qadamlar qaytmaydi','Xato yoki asosiy muvaffaqiyat. Qo‘shimcha natijani alohida tekshir',lookup,obj=t['effects'],kind='IF_APPLICABLE')
    yield row('ACK','RESPONSE','Saqlash tasdiqlangan, javob uzildi',p['handler'],done,'Yo‘q',ack,after)
    if p['ui_status']!='NO_V2_PATH':
        yield row('CLIENT','CLIENT','Javobdan keyin decode, mounted, apply yoki refresh uzildi',
            expand(ui['source']) if ui else (p['flutter'] if p['ui_status']=='CALL_SITE' else p['api']),
            done,'Client holati serverni qaytarmaydi',notice,ui['next_attempt'] if ui else lookup,
            fn=ops[k]['client'],obj=ui['late'] if ui else 'Client invariant UNKNOWN',kind=p['ui_status'])
def build():
    cases=[case_rec(r) for r in faults]
    assert len({r['case_id'] for r in cases})==len(cases)
    table('failure-scenarios/scenarios.csv',cases)
    points_all=[q for k in ops for q in points(k)]
    assert len(set(q['fail_id'] for q in points_all))==len(points_all)
    table('failure-matrix.csv',points_all)
    print(len(cases),Counter(r['status'] for r in cases),len(points_all),Counter(r['phase'] for r in points_all))
    print('no DML site',[(q['operation_id'],q['function']) for q in points_all if q['phase']=='CALL'])
if __name__=='__main__':build()
