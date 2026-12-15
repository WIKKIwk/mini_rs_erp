"""Static storage evidence by operation. A SQL site is a possibility, never a hit count."""
from walk import *
def stmtid(q):
    return 'SQL-'+hashlib.sha256(q['site'].encode()).hexdigest()[:10].upper()
def haswrite(q):
    return any(t!='R' for t,b in access(q))
def sqmode(q):return join((a for a,b in access(q)),'') or 'control'
def augment(f,q,x):
    # These are closed, literal sets picked in Rust before formatting the query.
    if '{table}' in q['statement']:
        if x['flow']=='mold_info':
            t={387:'product',394:'paddon',397:'archive_paddon'}[x['route']]
            entries=[('I' if 'INSERT INTO' in q['statement'] else 'U')+':mini_qolip_'+t+'_information']
        elif x['flow'] in ('pr_wh_edit','block_rename'):
            tables=['qolip_locations','qolip_cell_qrs','qolip_checkouts']
            if 'SET warehouse=' in q['statement']:tables+=['raw_material_stock','finished_goods_stock','gscale_receipts','rps_batches']
            entries=['U:mini_'+v for v in tables]
        elif x['flow']=='block_drop':
            tables=['qolip_cell_qrs','qolip_locations'] if 'block' in q['statement'] else ['raw_material_stock','finished_goods_stock']
            entries=['D:mini_'+t for t in tables]
        else:raise ValueError((f,q))
        return dict(q,access=','.join(entries))
    if 'mini_reset_order_events(' in q['statement']:
        return dict(q,access='D:mini_raw_material_events')
    return q
def extra(f):
    if 'preparation' in f.file and any(w in f.body for w in ('AVAILABLE_STOCK','PADDON_STOCK','free_in_warehouse!')):
        for n in ('free_in_warehouse','physically_in_warehouse'):
            yield from GLOBAL[n]
def allowed(x,f,q):
    """Prune mutually exclusive actions. Other optional scopes remain explicitly conditional."""
    k=x['slug'];v=x['flow'];s=q['statement']
    if k=='AUTO-ORDER' and ('mini_order_creation_receipts' in s or f.name=='create_order_atomic' and 'pg_advisory_xact_lock' in s):return False
    if v=='cut_action' and k not in {'CUT-FINISH','CUT-DETACH'} and f.name in {'post_cutting_receipt','upsert_raw_material_stock_tx','insert_raw_material_event_tx','post_cutting_rolls'}:return False
    if v=='transfer_action':
        if f.name=='release_transfer_assets_tx' and k not in {'TRANSFER-REJECT','TRANSFER-CANCEL'}:return False
        if f.name=='dispatch_transfer_assets_tx' and k not in {'TRANSFER-DISPATCH','TRANSFER-APPROVE'}:return False
        if f.name in {'receive_transfer_assets_tx','received_preparation_lot','record','ensure_qolip_receive_block_tx'} and k in {'TRANSFER-REJECT','TRANSFER-CANCEL'}:return False
    if k=='REJECT':return f.name=='resolve_completion_request_decision'
    if k=='LINK-REJECT' and haswrite(q):return 'mini_material_link_requests' in q['access']
    if v in {'bosma','lam','rezka'} and haswrite(q):
        for a,b in access(q):
            if a in 'IUD' and b in ('mini_bosma_astatka_reports','mini_laminatsiya_astatka_reports','mini_rezka_astatka_reports'):
                return b==dict(bosma='mini_bosma_astatka_reports',lam='mini_laminatsiya_astatka_reports',rezka='mini_rezka_astatka_reports')[v]
    if not haswrite(q):return True
    if v in ('queue','repause','temp','stage_freeze','stage_thaw','stop','order_thaw','lam_shift'):
        tables={b.removeprefix('mini_') for t,b in access(q) if t!='R'}
        if 'returned_paint_requests' in tables and k!='FINISH':return False
        if f.name=='after_start_tx' and k!='START':return False
        if f.name=='after_claim_tx' and k not in {'START','RESUME','MERGE'}:return False
        if f.name=='save_checkout_tx' and k not in {'START','RESUME'}:return False
        if f.name=='mark_raw_material_stock_consumed_tx' and k not in {'FINISH','OUTPUT','LAM-SHIFT','DETACH','PAUSE','FREEZE','EARLY','ORDER-FREEZE','STAGE-FREEZE'}:return False
        if f.name=='mark_raw_material_stock_in_use_tx' and k not in {'START','RESUME','MERGE'}:return False
        if 'print_preflight_holds' in tables and k not in {'START','FREEZE','EARLY','ORDER-FREEZE','STAGE-FREEZE'}:return False
        if f.name=='assign_outputs' and k not in {'FINISH','OUTPUT','DETACH','PAUSE'}:return False
        if 'waste_bin_entries' in tables and k in {'START','RESUME','REPAUSE','TEMP-PAUSE','ORDER-THAW','STAGE-THAW'}:return False
    return True
def opgraph(x):
    return graph(dbroots(x))
def supplemental_reads(x):
    # These are independent SELECTs in the handler/service chain, outside the storage unit.
    k=x['slug']
    if k in ('ORDER','AUTO-ORDER','MAP'):
        yield H['E:src/db/postgres_production_map_parts/maps.rs:26']
    if k=='ORDER':
        yield H['E:src/db/postgres_mini_order.rs:191']
    if k in ('BATCH','TARE','BATCH-PRINT','BATCH-CONFIRM','BATCH-STOP'):
        yield H['E:src/db/postgres_rps_batch.rs:20']
    if k in ('BATCH-PRINT','BATCH-CONFIRM'):
        for n in ('material_receipt_by_barcode','raw_material_stock_by_barcode'):
            yield next(f for f in D[n] if f.file=='src/db/postgres_gscale_receipt_store.rs')
    if k in ('LAM-SHIFT','REMAINDER'):
        yield H['E:src/db/postgres_production_map/lamination_settings.rs:15']
    if k=='REZKA-ASSIGN':
        yield H['E:src/db/postgres_production_map/order_query/helpers.rs:345']
def active_sql(x):
    links=opgraph(x)
    seen=set()
    for f in list(links)+list(supplemental_reads(x)):
        for v in statements(f)+list(extra(f)):
            if v['site'] in seen:continue
            q=augment(f,v,x)
            if not allowed(x,f,q):continue
            seen.add(q['site'])
            yield f,q
def get_tables(x):
    m=defaultdict(set)
    for f,q in active_sql(x):
        for code,t in access(q):m[code].add(t)
    return m
def table_summary(x):
    m=get_tables(x)
    return {a:join(sorted(m[z]),',') or '—' for z,a in [('R','select_or_join'),('I','insert'),('U','update'),('D','delete')]}
def sql_sites(f,rx):
    return [loc(f.file,n) for n,t in enumerate(lines(f.file)[f.start-1:f.end],f.start) if re.search(rx,t) and not t.lstrip().startswith('//')]
def program(x):
    return x['id']
def lock_kinds(q):
    return re.findall(r'(?i)\b(?:FOR\s+(?:NO KEY )?UPDATE(?: OF [\w.]+)?|FOR\s+(?:KEY )?SHARE|pg_(?:try_)?advisory\w+|lock table|SKIP LOCKED|NOWAIT|mini_lock_order_edit_history)\b',q['statement'])
def build():
    dictionary={};mapping=[];helpers={};uses=defaultdict(set);rollup=[]
    for k,x in ops.items():
        links=opgraph(x)
        for f,caller in links.items():
            edge=(caller.at if caller else 'ENTRY',f.at)
            if edge not in helpers:helpers[edge]=dict(caller=edge[0],callee=ev(f),end=f.end,flows=[],commit=REV['E'])
            helpers[edge]['flows'].append(x['flow'])
        tags=[]
        for f,q in active_sql(x):
            idx=stmtid(q);tags.append(idx)
            uses[idx].add(q['access'])
            item=dict(sql_id=idx,site=q['site'],function=q['fn'] or 'CONST / include',owner=q['owner'],flags=q['flags'],statement=q['statement'],commit=REV['E'])
            assert dictionary.setdefault(idx,item)==item
            mapping.append(dict(operation=x['id'],sql_id=idx,via=ev(f),mode=sqmode(q),access=q['access'],flow=x['flow'],boundary='STORAGE' if f in links else 'OUTSIDE'))
        rollup.append(dict(**baseop(x),storage=join(map(ev,dbroots(x))),**table_summary(x),sites=join(tags,','),commit=REV['E']))
    table('operations/sql.csv',(dict(**i,access_options=join(sorted(uses[s]))) for s,i in sorted(dictionary.items(),key=lambda a:a[1]['site'])))
    table('operations/operation-sql.csv',mapping)
    table('operations/helpers.csv',(dict(x,flows=join(x['flows'],',')) for x in helpers.values()))
    table('operations/read-write.csv',rollup)
    print(len(dictionary),'SQL sites',len(mapping),'links',len(helpers),'helper edges')
    print('Outside SQL', [r['operation_id'] for r in rollup if all(r[k]=='—' for k in ['insert','update','delete'])])
    print('No migration name:',sorted({b for q in mapping for t,b in access(q) if b not in ddl_names() and b not in ('mini_qolip_effective_product_molds','mini_raw_material_paddon_issue_history','mini_production_order_number_seq')}))
if __name__=='__main__':build()
