"""Finite failure scenarios for reviewed V2 call paths. No network code is executed."""
from replay import *
loss=group_rules('loss.psv')
modes={
 'REPEAT':('ACK yutildi, yana bosdi','A muvaffaqiyatli saqladi. B oldingi input bilan keldi','A saqlandi. B natijasi replay qoidasida','Aga success yo‘q. B aynan saqlangan tanani yuboradimi yoki yangi key oladimi, ikkisini ajrat'),
 'BEFORE':('Jo‘natishdan avval aloqa yo‘q','A yetib kelmadi','Bu chaqiriqdan yangi yozuv yo‘q','Mahalliy forma yoki pending qolishi mumkin. Server qabul qilmaganini faqat yuborilmaganligi aniq bo‘lsa bilamiz'),
 'RECEIVED':('Server oldi, ulanish uzildi','Handler kirgan. Task davom etishi yoki bekor bo‘lishi mumkin','Noma’lum. Saqlangan yoki yo‘q. Aktiv TX tashlansa rollback','Xato yoki kutish, server qarori ko‘rinmaydi'),
 'INFLIGHT':('Saqlash tugashidan oldin client kutishi tugadi','Handler hali qadamda yoki lockda, B yetib kelishi mumkin','Tasdiqsiz. Server keyin commit yoki rollback qilishi mumkin','Timeout readback birinchi yozuvdan oldin qaytishi mumkin. Birinchi bo‘sh GET yakuniy isbot emas'),
 'AFTER':('Saqlashdan keyin timeout','Effekt yakunlandi, HTTP yoki parse xatosi','Birinchi effekt saqlangan','Xato ko‘rinishi yoki tasdiq kelmasligi mumkin. Avval natijani izla'),
 'CLOSE':('Javobdan oldin app yopildi','A yetib borgan bo‘lsa davom etishi mumkin','Saqlash chegarasiga bog‘liq, UI yopilishi rollback emas','Sahifa yo‘q. Snackbar, finally va refresh bajarilishi kafolatsiz'),
 'RESTART':('Ilova qayta ochildi','Oldingi request holati noma’lum. Yangi o‘qish kerak','Saqlangan ma’lumot va ehtimol kechikayotgan A','Widget xotirasi yo‘q. Diskdagi pending bo‘lsa serverdagi natija bilan solishtir'),
 'PHONE':('Boshqa telefon davom ettiradi','B alohida sessiya va ehtimol boshqa actor','Bir xil durable obyekt, actor kaliti turli bo‘lishi mumkin','Bda A local pending va in-flight lock yo‘q. Huquq va current holatni qayta ol'),
 'ORDERING':('Eski o‘qish yangi natijadan keyin qaytdi','Oldingi snapshot R1, A saqlaydi, yangi R2. UIga R2 keyin R1 yetadi','Faqat javob tartibi yozuvni o‘zgartirmaydi','Commitdan oldingi GET joriy ruxsatni qaytarmasligini tekshir')}
def rows_for(k):
    r=loss[k];t=tx[k];p=paths[k];z=replay[k]
    assert p['ui_status']=='CALL_SITE'
    assert not list(errors(r['source'])),(k,list(errors(r['source'])))
    for m,(title,backend,db,client) in modes.items():
        if t['classification']=='FILE_STATE':
            db={'BEFORE':'Xotira va JSONga bu chaqiriq tegmaydi','REPEAT':'A saqlangan, B yana tekshiradi','AFTER':'A xotira va JSONga yozgan','ORDERING':'UI reorder xotira yoki faylni o‘zi yangilamaydi'}.get(m,'JSON va xotira farq qilishi mumkin. DB roli deb qabul qilmang')
        elif m!='BEFORE' and t['classification']=='SPLIT_POSSIBLE':db+='. Qadamlarni ajrat. '+t['partial']
        note=r['visible']
        if m in {'RESTART','PHONE','CLOSE'}:note=r['on_reopen'] if m!='PHONE' else 'A qurilmasini tekshirish imkoni bo‘lmasa serverdan aniqlang. '+z['recover']
        if m=='ORDERING':note=r['late']
        if m=='BEFORE':note='Xato yoki lokal rad. '+r['guard']
        retry={'BEFORE':'Aniq not-sent bo‘lsa asl niyat va guardlarni saqlab qayta urin',
               'ORDERING':'Eski response bilan keyingi write ochilmasin. '+r['late'],
               'INFLIGHT':z['during']+'. '+r['next_attempt'],
               'PHONE':z['new_key']+'. '+r['next_attempt']}.get(m,r['next_attempt'])
        yield dict(scenario_id=key('NET',k+'-'+m),operation_id=op(k),tx_id=t['tx_id'],idempotency=key('IDEMP',k),
            phase=m,condition=title,intent=r['intent'],backend=backend,database=db,flutter=client,visible_or_recovery=note,
            retry=retry,duplicate_class=classes[z['class']],on_repeat_after_commit=z['same'],new_key=z['new_key'],
            side_effect=z['side'],reconcile=z['recover'],case_basis='STATIC_CONDITIONAL',ui_source=expand(r['source']),
            server_source=expand(z['source']),handler=p['handler'],**commit())
def build():
    items=[r for k in loss for r in rows_for(k)]
    assert len(set(r['scenario_id'] for r in items))==len(items)
    table('lost-responses/scenarios.csv',items)
    cards=[]
    for k,p in paths.items():
        r=loss.get(k);z=replay[k]
        cards.append(dict(operation_id=op(k),business=p['business'],ui=p['ui_status'],detail='PHASES' if r else 'SERVER_REPLAY',
             client_guard=r['guard'] if r else 'UNKNOWN',on_timeout=r['visible'] if r else 'UNKNOWN',
             after_reopen=r['on_reopen'] if r else 'UNKNOWN',next_tap=r['next_attempt'] if r else 'UNKNOWN',
             late=r['late'] if r else 'UNKNOWN',backend=z['same'],other_id=z['new_key'],recovery_check=z['recover'],
             tx_id=tx[k]['tx_id'],replay_id=key('IDEMP',k),ui_source=expand(r['source']) if r else p['flutter'],
             server_source=expand(z['source']),**commit()))
    table('recovery/actions.csv',cards)
    write('recovery/paths.md','# Mobil tiklash bo‘yicha kuzatilgan yo‘llar\n\nBir satr birga tekshirilgan Flutter yo‘lini bildiradi. Oxirgi ustun muhandis tekshiruv tartibini ham beradi. Hamma tavsiyalar UI orqali avtomatik bajarilmaydi. [Manbalar](actions.csv).\n\n'+mdtable(['Amal','Xato yoki timeoutda','Qayta ochganda','Keyingi urinish'],[(' '.join('`'+k+'`' for k in r['operations'].split()),r['visible'],r['on_reopen'],r['next_attempt']) for r in model('loss.psv')]))
    print(len(loss),'ops',len(items),'conditional cases',len(cards),'recovery paths')
if __name__=='__main__':build()
