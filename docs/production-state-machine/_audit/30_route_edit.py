ref('lak','c:flexo_lak','history_retained','selected_roll_stage','selection_token','strict_queue','for_order','validate_route','sync_template_route')
ref('lakon','c:flexo_lak/edit','plan_selection',86,123,150,247,292,322,382,'handled_rolls')
ref('lakoff','c:flexo_lak/removal','plan_disable',177,207,240,'restore_roll','plan_reenable')
ref('lakapi','a:admin/production_maps_order_edit',24,(122,159))
ref('lakpg','b:postgres_mini_order/order_edit/flexo_lak','edit_flexo_lak',74,113,157,170,201,241,258,'place_on_map','append_to_flexo_queue')
group('c:tests/cold_glue_workflow',"""lakflow 205 Bosma ruloni claim, lakdan rezkaga output.
laknode 266 Tanlangan predecessor QR.
lakedit 345 QR, eski rezka route, direct va retained, token va partial.""")
group('p:wip_route_tests',"""lakpg 239 Hozirgi rulonlar bir marta, eskirgan token, disable, retained va reenable.
lakpos 466 Ishlatilmagan stage ko‘chadi, claimed rulon qoladi.""",'postgres')
role('lak','Buyurtma yoki xarita muharriri','AdminAccess | ProductionMapManage | ProductionOrderEdit. MapEdit bo‘lsa ProductionMapEdit ham.','Map ID va revision, actor faqat PUTda.','apparatus:default:asset-005 kanonik Flexo. Capacity va queue shu IDda.','Ish oqimi Laminate. Material va tooling NotRequired. Metal bosma chiqishi.','lak lakapi')
guard('lak','Metal, opening intake yo‘q, global hold va early_close yo‘q, released yoki in_progress. Valid catalog, aniq yo‘l, to‘xtamagan downstream, width va successor mos.','lak lakpg lakon','GET preview blocked_reason yoki save Locked.','lakedit lakpg')
guard('lakconfirm','Map edit, partial yoki disable uchun ayni lock ostidagi token. Fingerprint, revision va aynan hozirgi rollar. Map placement expected_revision mos.','lakapi lak lakpg','Birinchi yoki eskirganida yangi preview, yozuvsiz. roll_confirmation yo‘q bo‘lsa conflict.','lakedit lakpg lakpos')
guard('lakpart','Locked downstream, ishlangan yoki actionable bo‘lmagan batch yoxud existing_stage. Kamida bitta aniq foydalanilmagan mos roll va ochiq successor kerak.','lakon lakpg','Noaniq yo‘l, allaqachon yopilgan yoki bo‘sh selection rad.','lakpg lakedit')
guard('lakremove','Saved binding yoki asl yo‘l tiklanadi. Noaniq yoki yopiq downstreamga o‘tkazish blok. Locked yoki ishlangan tarixni buzmaydi.','lakoff lakpg','Locked.','lakpg lakpos lakedit')
guard('lakpos','after_node_id mos, position o‘zgargan. Oldingi stage olib tashlana oladi va lock history qolmaydi.','lakpg lakon lakoff','Ishlangan joyni ko‘chirish mumkin emas.','lakpos')
ent('lacquer','Flexo lak marshruti','order × node, edge.branch, roll binding','mini_production_maps, queue sequences, mini_orders.calculation_edit_log, progress batches','O‘sha fizik Flexo uskunasi shu yo‘lda laminatsiya profilida. Faqat yangi marshrut ta’siri aks etadi.','lak lakon lakoff lakpg','Asl yo‘l → to‘liq yoki tanlangan lak → bevosita yo‘l yoki tarix saqlangan holda o‘chirish.','map order queue wip stage machine')
sts('lacquer',"""direct flexo_lak node yo‘q.
full flexo_lak=true node, tanlangan yoki retained branch yo‘q.
partial branch=flexo_lak_selected_rolls. Yangi output default asl yo‘lda.
retained branch=flexo_lak_retained_rolls. Calculation flexo_lak=false, tarixiy node va ishlangan yo‘l bor.""",kind='derived')
facet('lacquer','token','direct full partial retained','EditStatus.confirmation_token va partial_count mavjud.','Snapshot javobdir. Qayta yubormaguncha mutatsiya yo‘q.','lakpg lakapi','lakpg')
def lakstep(a,m,title,pre,gs_,change,back,revflag=False):
    action('lacquer',a,m,title,'lak',pre,gs_,'lak lakon lakoff lakpg lakapi',change,'map order queue wip stage',upd='Map, tanlangan batch bindinglari, calculation options/revision va zarur sequence.',delete='Tarixsiz disable da faqat pending queue state.' if a=='disable' else '',hist='Actor, before/after, calculation_edit_log, direct_edges yoki roll_ids. QR o‘zgarmaydi.',side='Commitdan so‘ng live. updated_at orqali asl navbat o‘rni saqlanadi.',back=back,other='-',reverse=revflag,flow='lacquer')
lakstep('enable','direct>full','To‘liq lak','Partial sharti yo‘q, oddiy yo‘lga ortiqcha token berilmaydi. MapEdit bo‘lsa token talab qilinadi.','lak','Kerakli yo‘l Flexo orqali. Yangi apparat sequencega qo‘shiladi.','Confirm bilan disable.')
lakstep('select','direct>partial','Qolgan rulonlarni tanlash','Taklifdagi ayni rollar tasdiqlandi.','lak lakpart lakconfirm','Faqat tanlangan actionable WIP. Asl to‘g‘ri edge saqlanadi.','Claim qilinmaganlarni qaytarish.')
lakstep('disable','full,partial>direct','Tarixsiz o‘chirish','Bosqich ishlanmagan, history=false.','lak lakconfirm lakremove','Asl yo‘l tiklanadi, sequence dan order chiqadi.','Qayta enable yangi qaror.',True)
lakstep('retain','full,partial>retained','Tarixni saqlab o‘chirish','Ishlangan, band yoki locked lak bosqichi bor.','lak lakconfirm lakremove','Olinmagan rollar tiklanadi. Ishlangani, node va sequence qoladi.','Flexo completed bo‘lmasa reenable.',True)
lakstep('reenable','retained>partial','Saqlangan yo‘lni qayta ochish','Flexo queue completed emas, qayta tanlash mumkin.','lak lakpart lakconfirm','Joriy tanlanganlar lakka, mounted roll joyida.','Yana tarix bilan o‘chirish.',True)
lakstep('move','full,partial>full:all full,partial>partial:some','Lak joyini o‘zgartirish','Map placement va barcha guardlar.','lak lakconfirm lakpos','Asl yo‘l virtual tiklanib yangi predecessor bilan birga commit.','Yangi joy ishlanmaguncha qayta edit.')
for var,cond in [('all','Yangi manba uchun partial sharti yo‘q.'),('some','Yangi manba uchun partial va kamida bitta tanlangan roll.')]:
    for name in ['full','partial']:
        row=rows[tid('lacquer',name,'move',var)]
        row['precondition']+=' '+cond
        if var=='some':row['guards']+=gs('lakpart')
rows[tid('lacquer','retained','move')].update(verdict='DENIED',target=stid('lacquer','retained'),precondition='Ishlangan stage ni boshqa joyga ko‘chirish rad. Shu joy reenable alohida.',database='Asosiy mutatsiya bajarilmaydi.')
action('lacquer','preview','*>=','Preview, eskirgan token yoki blocked_reason','lak','Map mavjud. GET yoki preview qaytargan PUT.','lakconfirm','lakpg lakapi','Map, sequence va WIP yozilmaydi.',side='Yangi token yoki sabab.',flow='lacquer')
cover('lacquer.direct.enable',vx='lakedit autolak lakflow')
cover('lacquer.direct.select',vxg='lakpg lakedit')
cover('lacquer.full.disable lacquer.partial.disable',vrx='lakpg')
cover('lacquer.partial.retain lacquer.retained.reenable',vrsxh='lakpg')
cover('lacquer.full.move.all',vx='lakpos')
cover('lacquer.direct.preview',vg='lakpg')
pair('lakpg','lacquer.direct.select lacquer.partial.disable lacquer.direct.select lacquer.partial.retain lacquer.retained.reenable')
link('lacquer','wip','Map edit','Faqat harakatga yaroqli QRlar yo‘li almashtiriladi. Claimed QR tarixda qoladi.','lakon lakoff lakpg','lakpg lakedit')
link('lacquer','apparatus','Order context','Fizik ID va navbat bir xil, ish profili laminatsiya.','lak','lakflow')
inv('lak','Qayta yo‘naltirish eski QR yoki consumer tarixini buzmasligi va tasdiqlangan ro‘yxatdan boshqa rulonni olmasligi kerak.','lacquer wip stage queue','lacquer.*.disable lacquer.*.retain lacquer.*.select lacquer.*.move','Fingerprint + selection token, lock, history branch.','Teng sondagi, lekin boshqa ID yoki revisionni stale deb bilish zarur.','lak lakoff lakon lakpg','lakpg lakedit lakpos','Bir vaqtda claim, map placement va history read.')
rev('lak','Lakni yoqish bevosita yo‘lni o‘zgartiradi.','Disable faqat erkin WIPni qaytaradi. Tarixsiz bo‘lsa pending va sequence tozalanadi.','Ishlangan node va batch, mounted claim, QR va revision log.','Noaniq route rad, ishlangan stage retained.','Eski token yozmaydi. Bir xil holat placement yo‘q bo‘lsa snapshot.','lakoff lakpg lakapi','lakpg lakpos')
scenario('lak','Tanlash → claim → disable → reenable','lacquer.direct.select lacquer.partial.retain lacquer.retained.reenable','Claimdan keyin eski token bilan preview yangilanadi. Yangi tasdiqdan so‘ng faqat qolgan rollar o‘zgaradi.','Ishlangan QR va navbat.','Yopilmagan apparatga yana ulash.','lakoff lakpg lakon','lakpg',loop=True,boundary=True)
