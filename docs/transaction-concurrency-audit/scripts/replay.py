"""Expand the reviewed business-request rules. A token match alone never classifies a request."""
from races import *
classes={'I':'IDEMPOTENT','C':'CONDITIONALLY_IDEMPOTENT','N':'NON_IDEMPOTENT','D':'DUPLICATE_REJECTED','U':'UNKNOWN'}
risk={'I':'Ayni muvaffaqiyatli kalit yoki maqsad holati takror effektni ushlaydi',
      'C':'Faqat ko‘rsatilgan shartda. Ko‘r-ko‘rona jo‘natmang',
      'N':'Hatto shu tana boshqa saqlash yoki fizik amalni boshlashi mumkin',
      'D':'Rad javobi birinchi amal muvaffaqiyatsiz bo‘lganini isbotlamaydi',
      'U':'Retry xavfsizligi tasdiqlanmagan'}
replay=group_rules('replay.psv')
assert replay.keys()==ops.keys()
locks=byop('locking/protection.csv')
def related(k):
    return [i for i,r in resources.items() if k in names(r)]
def rollback(k):
    b=tx[k]['classification']
    if b=='FILE_STATE':return 'DB rollback yo‘q. Xotira va fayl farqini tekshir, yangisini bosma'
    if b=='BEST_EFFORT':return 'Bitta yozuv kafolatsiz, sessiya va profilni qayta tekshir'
    if b=='SPLIT_POSSIBLE':return 'Joriy TX bekor. Oldingi commit yoki tashqi natija saqlanishi mumkin. Avval bosqichlarni solishtir'
    return 'Rollback tasdiqlansa shu TXning biznes DMLi yo‘q. Key va preconditionni saqla, fizik effekt va ketma-ket raqamni alohida tekshir'
def build():
    a=defaultdict(list)
    for r in rows('idempotency/keys.csv'):
        for target in r['operations'].split(','):a[slug(target)].append(r)
    races=rows('race-conditions/scenarios.csv')
    result=[]
    for k,r in replay.items():
        assert not list(errors(r['source'])),(k,list(errors(r['source'])))
        t=tx[k];p=paths[k];c=r['class']
        def tokens(ui):
            return refids(term for item in a[k] if (item['layer'] in {'flutter','api'})==ui for term in item['terms'].split(',') if term!='requireToken')
        result.append(dict(replay_id=key('IDEMP',k),operation_id=op(k),business=p['business'],method=p['method'],endpoint=p['path'],
            classification=classes[c],business_key=r['identity'],exact_after_commit=r['same'],same_intent_new_id=r['new_key'],
            same_key_other_payload=r['changed'],while_first_pending=r['during'],after_known_rollback=rollback(k),
            transaction_retry=locks[k]['retry'],duplicate_effect=risk[c],remaining_side_effect=r['side'],
            confirm_success=r['recover'],ui_token_candidates=tokens(True),server_token_candidates=tokens(False),
            tx_id=t['tx_id'],lock_id=locks[k]['lock_id'],invariants=refids(inv(i) for i in related(k)),
            constraints_and_guards=docs(resources[i]['controls'] for i in related(k) if k in resources[i]['writers'].split()),
            sql_ids=refids(refs(k,r'request_id|request_json|idempoten|receipt|event_id|expected_revision|ON CONFLICT|RETURNING|token|fingerprint')),
            same_operation_cases=refids(s['race_id'] for s in races if op(k)==s['operation_a']==s['operation_b']),
            handler=p['handler'],storage=p['storage'],source=expand(r['source']),**commit()))
    result.sort(key=lambda r:list(ops).index(slug(r['operation_id'])))
    table('idempotency-matrix.csv',result)
    print(len(result),Counter(r['classification'] for r in result))
if __name__=='__main__':build()
