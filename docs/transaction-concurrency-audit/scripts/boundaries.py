"""A transaction path is counted once per intent. Shared implementation sites are counted separately."""
from database import *
GROUPS={v:r for r in model('boundary.psv') for v in r['flows'].split()}
assert set(GROUPS)==set(roots)
FILES={'ASSIGN','REZKA-ASSIGN','ROLE'}
MULTI={'START','RAW-UNLINK','ALERT','MAP-ORDER','EARLY','ORDER-FREEZE','ORDER-THAW','WORKER-OFF','PREP-LOGIN','SCALE-PRINT','BATCH-PRINT','BATCH-CONFIRM','CALC-MATERIAL','LINK-CHECK'}
def status(x):
    k=x['slug']
    if k in FILES:return 'FILE_STATE'
    if k=='STOCK-PRINT':return 'BEST_EFFORT'
    if k in MULTI:return 'SPLIT_POSSIBLE'
    if x['flow'] in ('hold','stage_freeze','link_decide','sequence'):return 'ALTERNATIVE_TX'
    if all(binfo(f)[0]=='STMT' for f in dbroots(x)):return 'STMT'
    return 'ONE_TX'
def family(x):return GROUPS[x['flow']]
def post_read(f):
    ls=sql_sites(f,r'\.commit\(|\.rollback\(')
    if not ls:return []
    i=int(ls[-1].rsplit(':',1)[1])
    return [loc(f.file,n) for n,t in enumerate(f.body.splitlines(),f.start) if n>i and re.search(r'\(pool,|\(&self.pool|load_paddon_summary|load_snapshot|fetch_asset|load_transfer',t)]
def binfo(f):
    if f.file.startswith('src/store/'):
        return 'JSON',f.at,'E:src/store/json_file.rs:36-48','save xatosida xotira qaytmaydi'
    if f.file.startswith('src/core/session/'):
        return 'SESSION',f.at,'E:src/core/session/manager.rs:170-185','PG rollback doirasida emas'
    if f.name=='update_formula_variant_shares':f=H['E:src/db/postgres_preparation/formula_shares.rs:33']
    if 'self.formula_write_transaction(' in f.body:
        helper=H['E:src/db/postgres_preparation/formula_shares.rs:4']
    elif 'self.begin(' in f.body:helper=H['E:src/db/postgres_preparation_parts/list_responsibilities.rs:286']
    else:helper=f
    begin=sql_sites(helper,r'\.begin\(')
    end=sql_sites(f,r'\.commit\(')
    rb=sql_sites(f,r'\.rollback\(')
    if begin:
        assert end,f
        return 'PG',join(begin),join(end),('explicit '+join(rb)+' + ' if rb else '')+'SQLx Drop ochiq TXni qaytarishni boshlaydi'
    stmts=[q['site'] for q in dbstat(f) if haswrite(q) or '{table}' in q['statement']]
    assert stmts,f
    return 'STMT',join(stmts),'statement muvaffaqiyatli tugasa implicit commit','xato bo‘lsa shu statement bekor'
def implid(f):return 'UNIT-'+hashlib.sha256(f.at.encode()).hexdigest()[:9].upper()
def info(x):
    k=x['slug'];g=family(x);fs=dbroots(x);bi=[binfo(f) for f in fs];part=status(x)
    fields={'BEST_EFFORT':'Tashqi amal bajarilib tarix yozilmasligi mumkin','SPLIT_POSSIBLE':'Oldingi mustaqil natijalar saqlanadi','FILE_STATE':'RAM va fayl farqlanishi mumkin','ONE_TX':'Bitta PG yozuvlar to‘plami. Ketma-ketlik raqami va tashqi ta’sirlar mustasno','STMT':'Bitta SQL o‘zgarishi. Oldin o‘qilgan ma’lumot eskirishi mumkin','ALTERNATIVE_TX':'Tanlangan holat o‘z TXida. Yarashtirish mustaqil bo‘lishi mumkin'}
    return dict(tx_id=key('TX',k),**baseop(x),classification=part,actors=g['roles'],storage_units=join(map(implid,fs)),functions=join(map(ev,fs)),validation_before=g['before'],inside=g['inside'],
     begin=join(b[1] for b in bi),commit=join(b[2] for b in bi),rollback=join(b[3] for b in bi),end=join(f.ref for f in fs),
     connection='Jarayon xotirasi va fayl' if k in FILES else 'pool statement' if part in ('STMT','BEST_EFFORT') else 'Unit ichida tx yoki uning PgConnection i. Alohida unitlar mustaqil',
     post_read=join(s for f in fs for s in post_read(f)) or '—',effects=g['after'],partial=fields[part],
     error='COMMIT yoki javob uzilsa natija noma’lum. Qayta o‘qish' if k not in FILES else 'write_pretty → xato, revert yo‘q',
     isolation='—' if k in FILES else 'RC explicit legacy move / SESSION_DEFAULT whole' if k=='SEQUENCE' else 'READ COMMITTED explicit' if k=='SEQ-MOVE' else 'SESSION_DEFAULT (RC sharti)',handler=ev(request(x['route'])),commit_sha=REV['E'])
def unit(f):
    tag,b,c,r=binfo(f)
    return dict(unit_id=implid(f),mode=tag,function=f.name,source=f.ref,begin=b,commit=c,rollback=r,after_read=join(post_read(f)) or '—',affected_check_sites=join(sql_sites(f,r'\.rows_affected\(')) or '—',commit_sha=REV['E'])
def build():
    records=[info(x) for x in ops.values()]
    units=[unit(f) for f in sorted({f for x in ops.values() for f in dbroots(x)},key=lambda z:z.at)]
    table('transactions/units.csv',units)
    table('transaction-boundaries.csv',records)
    print('Operation classification',Counter(r['classification'] for r in records),'units',Counter(r['mode'] for r in units))
if __name__=='__main__':build()
