"""Reviewed schedules with joins to both entry points and actual overlapping predicates."""
from conflicts import *
prefixes={'PM':'E:src/db/postgres_production_map/','C':'E:src/core/production_map/',
          'P':'E:src/db/postgres_production_map_parts/','D':'E:src/db/postgres_',
          'H':'E:src/http/handlers/admin/production_maps/','V':'V:lib/src/',
          'U':'V:lib/src/features/production/presentation/orders/','A':'V:lib/src/core/api/',
          'G':'E:crates/mini_rs_gscale_domain/src/service/'}
migrations={x['migration'][:4]:x['source'].rsplit(':',1)[0] for x in rows('postgresql/registry.csv')}
areas={'planning':'Xarita, navbat va qaror','session':'Ish sessiyasi','assignment':'Xodim va uskuna',
       'material':'Xomashyo va og‘irlik','roll':'Rulon va WIP','history':'Natija, jurnal va tarix',
       'scale':'Tarozi, EPC va yorliq','logistics':'Harakat, chiqindi va bichim'}
def expand(s):
    s=re.sub(r'(?<!\S)M/(\d{4})(?=:)',lambda m:migrations[m[1]],s)
    return re.sub(r'(?<!\S)(PM|C|P|D|H|V|U|A|G)/',lambda m:prefixes[m[1]],s)
def errors(s):
    for site in expand(s).split():
        m=re.fullmatch(r'([EV]):([^:]+):(\d+(?:-\d+)?(?:,\d+(?:-\d+)?)*)',site)
        if not m:yield (site,'format');continue
        if m[2] not in filelist(m[1]):yield (site,'file');continue
        n=len(lines(m[2]))
        for z in m[3].split(','):
            if not 1<=int(z.split('-')[0])<=int(z.split('-')[-1])<=n:yield (site,n)
@functools.lru_cache(None)
def filelist(repo):return set(files(repo))
def event(k,ix):
    return docs(direction(i,k)[1] for i in ix if k in names(resources[i]))
def make(s,g):
    a,b=s['a'],s['b']
    ix=s['resources'].split()
    assert not set(ix)-resources.keys()
    p=pair(a,b)
    shared=[i for i,x,y in g.get(p,[]) if i in ix]
    assert shared or s['phenomenon']=='DISJOINT_KEYS',s['code']
    assert not list(errors(s['source'])),(s['code'],list(errors(s['source'])))
    return dict(race_id=key('RACE',s['code']),area=s['area'],title=s['title'],pair_id=pair_code(a,b) if shared else '',
        operation_a=op(a),operation_b=op(b),tx_a=tx[a]['tx_id'],tx_b=tx[b]['tx_id'],roles=docs([tx[a]['actors'],tx[b]['actors']]),
        invariants=refids(inv(i) for i in ix),shared_invariants=refids(inv(i) for i in shared),
        phenomenon=s['phenomenon'],status=s['status'],severity=s['severity'],confidence=s['confidence'],lab=s['lab'],
        given=s['given'],barrier=s['barrier'],timeline=' → '.join('T'+str(n)+' '+step for n,step in enumerate(s['steps'].split('~'),1)),
        response_a=s['expect_a'],response_b=s['expect_b'],expected=s['expected'],possible_actual=s['actual'],
        protections=docs(resources[i]['controls'] for i in ix),source=expand(s['source']),
        db_a=paths[a]['storage'],db_b=paths[b]['storage'],sql_a=event(a,ix),sql_b=event(b,ix),
        proposal=s['proposal'],regression=s['regression'],gap_id=key('GAP',s['code']),**commit())
def render(s,r):
    return '\n'.join([f"## {r['race_id']} · {r['title']}",'',
        f"**{r['status']}** · {r['phenomenon']} · {r['severity']} · {r['confidence']} · {r['lab']} · {r['gap_id']}",'',
        f"A `{r['operation_a']}` · B `{r['operation_b']}`. {r['roles']}.", '',
        f"**Boshlanish.** {r['given']}",f"**Sinxronlash.** {r['barrier']}",'']+
        [f"{i}. {t}" for i,t in enumerate(s['steps'].split('~'),1)]+['',
        f"- A — {r['response_a']}. B — {r['response_b']}.",
        f"- **Kutiladi.** {r['expected']}",
        f"- **Kod yo‘lida.** {r['possible_actual']}",
        f"- **Nazorat.** {r['regression']}",'',
        ' · '.join('`'+x+'`' for x in r['source'].split()),'',
        f"{r['invariants'].replace(',',', ')} · {r['pair_id'] or 'Kalitlar alohida'}",''])
def build():
    scenarios=model('races.psv')
    g=summary()
    items=[make(s,g) for s in scenarios]
    assert len(set(r['race_id'] for r in items))==len(items)
    table('race-conditions/scenarios.csv',items)
    index=[]
    for area,title in areas.items():
        block=[(s,r) for s,r in zip(scenarios,items) if s['area']==area]
        write('timelines/'+area+'.md','# '+title+'\n\n[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)\n\n'+'\n'.join(render(s,r) for s,r in block))
        for s,r in block:index.append([f"[{r['race_id']}]({area}.md)",r['title'],r['phenomenon'],r['status']])
    assert len(index)==len(items)
    write('timelines/README.md','''# Ikki yoki uch ishtirokchi bo‘yicha tartiblar

Dastlabki 36 qator topshiriqdagi misollar tartibida. Qolganlari manba tekshiruvidan. [CSV](../race-conditions/scenarios.csv) da tanlangan resurslar bo‘yicha SQL manzillari, ikkala saqlash funksiyasi va Git SHA bor. `sql_a/b` shu yo‘l uchun nomzodlar, bajarilgan trace emas. [SQL matnlari](../operations/sql.csv), [DDL](../postgresql/ddl.csv), [alohida testlar](../missing-tests/README.md). Keltirilgan kod satrlari ketma-ketlikni cheklaydi. E ERP, V mobil. Tartibdagi bir raqam ichida bir ishtirokchining bir necha SQL amali bo‘lishi mumkin.

Odatda A va B alohida so‘rov va mustaqil connection, C uchinchi oldingi yoki oraliq harakat. M — bir canonical apparatus, S — bitta session, O — order. Commitlar aniq ajratilgan. Guard sabab bir nusxada parallel tayyorgarlik yopiq bo‘lsa `PG2` uchun xotirasi mustaqil ikkita service bilan sinov mo‘ljallangan. Serverlar soni aniqlanmagan. `PG` uchun bitta service va ikki connection, `RUST` uchun izolyatsiyalangan store. READ COMMITTED sharti [izolyatsiya qaydlarida](../postgresql/README.md). `OK` handler muvaffaqiyatini yoki ko‘rsatilgan service natijasini bildiradi. Kodda alohida post-read bo‘lsa xatosi boshqa tajriba. Vaqtni kutish sinxronlash vositasi emas.

PROTECTED yozuvida severity himoya buzilsa mumkin bo‘lgan oqibat. Bu yozuvlar topilma soniga kirmaydi. STATICALLY_PROVEN ham PostgreSQLda bajarilgan sinov degani emas. Har bir timeline shartli, faqat ko‘rsatilgan actor, input va tartib uchun.

'''+mdtable(['ID','Nomi','Hodisa','Baho'],index))
    print(len(items),'schedules',Counter(r['status'] for r in items),Counter(r['phenomenon'] for r in items))
if __name__=='__main__':build()
