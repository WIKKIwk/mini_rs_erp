"""Per-operation boundary sketches. A node is a possible storage entry, not a guaranteed call."""
from failures import *
groups={
 'BIN-REGISTER':('settings','Chiqindi, xodim, apparat va ruxsat'),
 'RELOCATE':('movement','Material harakati va bog‘lanishlar'),
 'MOLD-SETTING':('orders','Karta, buyurtma va navbat'),
 'APPROVE':('queue','Ish, yakun va order boshqaruvi'),
 'PALLET-ACTIVE':('package','Paddon, ombor va split'),
 'PREP-SET':('preparation','Tayyorlov va bichim'),
 'FORMULA-SET':('receipt','Retsept, kirim, bo‘yoq va tarozi'),
 'COMBO':('equipment','Qolip, joy va katalog')}
ordering={
  'START':'1 → [faqat tegishli skan bo‘lsa 2, Err → warn]',
  'MAP-ORDER':'[1 yoki 2] → [fallbackda 3, Err → restore urinish]',
  'SCALE-PRINT':'drayver || 1 → [OK bo‘lsa 2, chop bo‘lmasa 3]',
  'BATCH-PRINT':'nusxa bo‘yicha [drayver → (1?) → 2? → 3 yoki 4] × N',
  'BATCH-CONFIRM':'client chop → [yangi EPC uchun 1 → 2 yoki reuse] → 3 yoki 4',
  'LINK-CHECK':'ID bo‘yicha 1 × N, oldingi commit saqlanadi',
  'RAW-UNLINK':'1 → [2?] → [3?]',
  'ORDER-THAW':'1 × N → 2, global thaw tarmog‘i',
  'ALERT':'har recipient uchun [1 → 2] → Telegram enqueue',
  'PREP-LOGIN':'[1 o‘qish?] → 1 yozish → [changed bo‘lsa 2]',
  'CALC-MATERIAL':'[1..5 orasidan tegishli sync chaqiruvlari] → 6',
  'WORKER-OFF':'1 → 2 → 3 → 4, birinchi Errda chiqish',
  'STOCK-PRINT':'client chop → 1 ixtiyoriy',
  'LINK-APPROVE':'oldingi reconcile? → 1 yoki 2', 'LINK-REJECT':'oldingi reconcile? → 1',
  'HOLD':'1 yoki 2','SEQUENCE':'1 yoki 2', 'STAGE-FREEZE':'1 yoki 2',
  'ORDER-FREEZE':'1 → 2 × N → 1? yoki bir targetga bitta yozuv',
  'EARLY':'1 → 2 × N → 1? yoki bir targetga bitta yozuv'}
def sketch(k):
    t,p=tx[k],paths[k]
    keytx=t['tx_id']
    a=[f"## {k}",'',f"**{p['business']}** · `{op(k)}` · `{keytx}` · {t['classification']}",'',
       '```text',f"{p['method']} {p['path']} → {p['handler'].split('@')[0]}",
       '  ↓ '+t['validation_before'],'  ↓ '+t['inside'],
       '  ↓ '+ordering.get(k,'1')]
    for i,(f,uid) in enumerate(unit_map(k).items(),1):
        u=units[uid]
        x=u['function']
        b={'PG':f'BEGIN → {x} → COMMIT | Err → rollback',
           'STMT':f'{x} → bitta SQL [implicit commit | abort]',
           'SESSION':f'{x} → store → cache',
           'JSON':f'{x} → RAM → temp → rename'}[u['mode']]
        a.append(f"  {i} [{uid}] {b}")
        if u['after_read']!='—':a.append('     ↳ commitdan so‘ng alohida o‘qish')
    a+=['  ↓ '+t['effects'],'  ↳ '+replay[k]['recover'],'```','',
        ' · '.join('`'+units[u]['source']+'`' for u in unit_map(k).values()),'']
    if affected(k):a+=[', '.join('`'+case_id(s)+'`' for s in affected(k)), '']
    return '\n'.join(a)
def build():
    groupset=defaultdict(list);index=[]
    for k in ops:
        if k in groups:group,title=groups[k]
        groupset[group].append(sketch(k))
        index.append(dict(operation_id=op(k),transaction=tx[k]['tx_id'],business=paths[k]['business'],
            diagram='diagrams/'+group+'.md#'+k.lower(),variant=ordering.get(k,'1'),
            source=paths[k]['storage'],**commit()))
    table('diagrams/index.csv',index)
    for g,title in groups.values():
        write(f'diagrams/{g}.md','# '+title+'\n\n[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)\n\n'+'\n'.join(groupset[g]))
    print(len(index),'diagrams',[(k,len(v)) for k,v in groupset.items()])
if __name__=='__main__':build()
