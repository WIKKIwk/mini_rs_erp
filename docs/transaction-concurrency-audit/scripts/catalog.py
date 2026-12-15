"""Review index. IDs use business intent, independent of route order."""
from paths import *
def model(file,sep='|'):
    with (AUDIT/'models'/file).open(newline='') as stream:
        return list(csv.DictReader(stream,delimiter=sep))
def key(prefix,slug):return prefix+'-'+slug+'-001'
ops={x['slug']:x for x in model('actions.psv')}
roots={x['flow']:[H[s] for s in x['roots'].split()] for x in rows('models/roots.csv')}
def annotate():
    by_route=defaultdict(list)
    for k,x in ops.items():
        i=x['route']=int(x['route'])
        x['id']=key('OP',k)
        assert request(i) and x['flow'] in roots and x['service'] and x['client']
        r=RT[i]
        assert r['route_method']=='ANY' or r['route_method']==x['method'],(k,i)
        assert not r['method_hints'] or set(x['method'].split('/'))<=set(r['method_hints'].split('/'))
        by_route[i].append(x['id'])
    return by_route
by_route=annotate()
def ev(f):return f.name+'@'+f.at
def dbroots(x):
    result=roots[x['flow']]
    if x['slug']=='LINK-REJECT':return result[:1]
    if x['slug']=='START':return result+[H['E:src/db/postgres_mini_order/order_edit.rs:503']]
    if x['slug'] in ('BATCH-CONFIRM','BATCH-PRINT'):return result[:2]+result[3:]
    if x['slug']=='CALC-MATERIAL':
        return [H['E:src/db/postgres_admin_catalog/'+s] for s in ('item_customer_writes.rs:204','item_customer_writes.rs:25','helpers.rs:121','item_customer_writes.rs:138')]+[H['E:src/db/postgres_admin_catalog_parts/part_02.rs:125']]+result
    return result
def vapi(x):
    for n in x['client'].split():
        if n!='-':
            f,=fn(n,'lib/src/core/api/')
            yield f
def front(x):
    for f in vapi(x):
        for h in cache_by('calls','target')[f.name]:
            if not h['site'].startswith('V:lib/') or '/api/' in h['site']:continue
            if x['route'] in (309,318,321) and {309:'preparation_materials_screen',318:'preparation_screen',321:'preparation_order_consumption'}[x['route']] not in h['site']:continue
            if x['route']==192 and 'rezka_frame_print' in h['site']:
                if x['slug'] not in ('OUTPUT','FINISH','ISSUE'):continue
            yield h
def human_route(x):
    return RT[x['route']]['path']
def baseop(x):
    return dict(operation_id=x['id'],business=x['title'],route_id=x['route'],flow=x['flow'])
def commit():
    return dict(erp_commit=REV['E'],mobile_commit=REV['V'])
def bridges(x):
    # Unique application entry, explicitly scoped where names overlap.
    i=x['route']
    hint={17:'combo',18:'admin/service/roles',54:'apparatus_standard/service',55:'apparatus_collections',56:'apparatus_collections',57:'apparatus_standard/service',58:'apparatus_standard/service',59:'factory_locations_parts',60:'factory_locations_parts',61:'factory_locations_parts',77:'admin/service/roles',89:'worker_groups.rs',119:'apparatus_standard/service',120:'calculate_materials_parts',121:'calculate_materials_parts',157:'apparatus_standard/service',184:'apparatus_standard/service',337:'core/returned_paint.rs',338:'core/returned_paint.rs',339:'core/returned_paint.rs',344:'calculate_orders',345:'calculate_orders',346:'calculate_orders',373:'rps_batch/service',375:'rps_batch/service',377:'rps_batch/service'}.get(i)
    if 93<=i<=97:hint='inventory_movements_parts/'
    for n in x['service'].split():
        if n=='delete_for_principal':
            yield H['E:src/core/session/manager.rs:160']
            continue
        if i<16 or i==117 and n=='get' or (i in (117,232,234) and n in ('create','cancel','split','decide','invalidate','report_issue')):continue
        if any(n==f.name for f in dbroots(x)) and i in (80,81,115,118,197,227,236,238,239,241,242,249,250,253,255,256,258,259,265,270,272,275,279,282,283,285,288,289,296,298,299,300,301,302,303,305,306,307,308,309,311,312,314,315,316,317,318,319,320,321,323,324,327,328,372):continue
        mask={'correct_progress_batch':'service_progress_correction','delete_for_principal':'session/manager','delete_role_assignment':'admin/service/roles','remove_worker':'core/worker_groups.rs','active_order_run_sessions_for_worker':'queue/service_parts/apparatus_sequences','save_production_map_with_order':'handlers/admin/production_maps_parts','record_batch_print':'handlers/rps_batch','sync_catalog_item':'handlers/admin/calculate_materials'}.get(n,hint)
        if any(n.startswith(w) for w in ('upsert_worker','update_worker','deactivate_worker')):mask='core/workers.rs'
        if 'warehouse' in n and i in (381,98,103):mask='core/warehouses_parts'
        eligible=[f for f in D[n] if (isprod(f) or f.file.startswith('crates/')) and not testfile(f.file)
          and '/memory' not in f.file and ('src/core/' in f.file or f.file.startswith(('src/http/handlers/','crates/')))
          and f.end>f.start and '{' in f.body and (not mask or mask in f.file)]
        eligible=[f for f in eligible if f!=request(i) and f.file!='src/core/mini_orders.rs' and '_store' not in f.file and '/store_port' not in f.file]
        prefer=[f for f in eligible if f.file.startswith(('src/core/','crates/')) and '_port' not in f.file and f.end-f.start>=2]
        if prefer:eligible=prefer
        if len(eligible)>1:
            # Prefer the real port delegate rather than a test impl or stub.
            direct=[f for f in eligible if ('.store' in f.body or '.repository' in f.body or 'self.inner' in f.body) and '.await' in f.body]
            if len(direct)==1:eligible=direct
        if len(eligible)==1:yield eligible[0]
def scope(i,r):
    if by_route[i]:return 'IN','Yozuvchi tarmoq yoki saqlanadigan sozlama'
    if i in (428,429,430):return 'LEGACY','Rezka repack porti bo‘yicha server ulanishi tasdiqlanmadi. Faol split R232'
    if i in (132,164,198,206,216,233,280,379,402,422):return 'DEVICE','Tayyorlash yoki chop. Alohida material kirimi sifatida sanalmadi'
    if i in (140,155,165,166,180,181,201,202,205,237,269,271,342,343,370,389):return 'QUERY','Hisob, oldindan tekshirish, tanlash, long poll yoki hisobot'
    if 167<=i<=175:return 'TRAINING','O‘quv muhiti'
    if r['method_hints']=='GET' or r['route_method']=='GET' or i in (392,399,400,403):return 'QUERY','O‘qish yo‘li. Ichki fon ishlari uchun mutlaq kafolat yo‘q'
    if 432<=i<=464 or 19<=i<=53 or i in (104,106):return 'ADJACENT','Umumiy ma’lumotnoma, ta’minot yoki alohida savdo va ombor jarayoni'
    if i in (110,112):return 'INFRA','Butun baza zaxirasi yoki import. Faqat R113 ga tegishli qism kiritildi'
    return 'OUT','Autentifikatsiya, profil, mustaqil chat yoki tizim ma’muriyati'
def build():
    sc=[]
    for i,r in RT.items():
        group,why=scope(i,r)
        sc.append(dict(route_id=i,method=r['route_method'],path=r['path'],review=group,reason=why,operations=join(by_route[i]),route=r['route'],handler=r['rust'],commit=REV['E']))
    table('operations/scope.csv',sc)
    records=[];links=[]
    for k,x in ops.items():
        i=x['route'];r=RT[i]
        us=list(front(x));ap=list(vapi(x));bs=list(bridges(x))
        status='CALL_SITE' if us else ('API_ONLY' if ap else 'NO_V2_PATH')
        records.append({**baseop(x),'flutter':join((h['owner'] or 'callback')+'@'+h['site'] for h in us) or 'UNKNOWN','ui_status':status,'api':join(map(ev,ap)) or 'UNKNOWN','method':x['method'],'path':human_route(x),'route':r['route'],'handler':ev(request(i)),'service':x['service'],'service_source':join(map(ev,bs)) or 'handler → store','storage':join(map(ev,dbroots(x))),**commit()})
        for h in us:
            links.append(dict(operation_id=x['id'],method=h['target'],parent=h['owner'],definition=h['parent'],call=h['site'],source=h['code'],commit=REV['V']))
    table('operations/paths.csv',records)
    table('operations/ui.csv',links)
    print(len(records),'operations',len([x for x in sc if x['review']=='IN']),'bindings',Counter(x['ui_status'] for x in records))
if __name__=='__main__':build()
