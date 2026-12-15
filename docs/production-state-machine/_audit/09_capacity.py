ref('capddl','g:34',(23,64))
ref('capddl2','g:35',1)
ref('captypes','c:capacity/mod','ApparatusCapacityProfile','ApparatusScheduleStatus','ApparatusDowntime','reserves_capacity','supports')
ref('capsvc','c:capacity/service','put_apparatus_downtime','schedule_apparatus_order',(129,156),(210,235),'cancel_apparatus_schedule_reservation','normalize_downtime','normalize_schedule_request')
ref('capdb','p:capacity/helpers','put_apparatus_downtime','put_apparatus_schedule_reservation',(165,210),'cancel_apparatus_schedule_reservation')
ref('capwin','c:capacity/scheduler','candidate_allowed_for_order','effective_duration_minutes','reservations_with_active_sessions','find_schedule_slot','fits_windows')
ref('caphttp','a:admin/production_maps_parts/part_01','production_map_capacity','production_map_capacity_downtime','production_map_schedule','production_map_schedule_cancel')
ref('capmove','p:transfer/helpers',(238,276))
ref('delmap','p:catalog/catalog','delete_map_by_id',(326,376))
group('c:capacity/tests',"""capid 249 Nom o‘zgarganda canonical ID saqlanadi.
capedit 274 Capacity profili effective schedule ni o‘zgartiradi.
capok 348 Setup va cleanup, konflikt hamda idempotency.
caprun 387 Reja, Start, Pause, Resume va Complete dagi schedule.
caplive 502 Rejasiz active run ham pausegacha reja sig‘imini band qiladi.
capdown 587 Downtime paytida Start rad.
capun 620 Cheksiz profile parallel intervalni qabul qiladi.
capalt 659 Asosiy apparat downtime bo‘lganda avvalgi bo‘sh alternative.
caproute 714 Route tashqarisidagi apparat rad.
caplevel 731 Downtime o‘tkaziladi, capability yo‘q bo‘lsa rad.
capcancel 774 Cancel qilingan rejadan keyin joy qayta beriladi.""",'memory')
ent('machine','Uskunaning joriy ishlab chiqarish bandligi','canonical_apparatus_id','mini_queue_states + mini_order_run_sessions + mini_print_preflight_holds, ExecutionCapacity','Bo‘sh degani aktiv queue sloti yo‘q. Ishga ruxsat uchun sig‘im, ish vaqti, assignment, route, control va navbat ham tekshiriladi. Katalog active bayrog‘i alohida.','qstat qpair run cap capcheck pre','Idle → trial yoki working. Pauza, yakun, cancel va safe stop slotni bo‘shatadi. Reja bandligi parallel hisoblanadi.','session queue preflight schedule downtime assignment apparatus')
sts('machine',"""idle Boshqa in_progress yoki print_preflight yo‘q va mos active run aniqlanmagan. Paused run bo‘lishi mumkin.
trial print_preflight queue va held/running/passed. Hali production run yo‘q.
working in_progress va mos active run. Unscheduled run ham ishlayotgan hisoblanadi.""",'qstat run qpair capcheck predb','derived')
facet('machine','blackout','idle trial working','Downtime faol va starts_at ≤ now < ends_at yoki keyingi 60 s ish oynasiga sig‘maydi','Yangi Start va Resume blok. Active run avtomatik bekor qilinmaydi.','cap capcheck capsvc','tmpdown capdown')
facet('machine','wait','idle trial working','Kamida bitta paused, frozen yoki roll_detached open ish','Yangi orderni faqat navbat va resurs guardlari bilan boshlash mumkin.','run qpair qseq','tmpurgent tmpseq')
facet('machine','limited','idle trial working','finite_capacity va band orderlar slot soniga yetgan yoki paused intervalni tiklash yangi overlap beradi','CapacityConflict. Unlimited profil ham queue exclusive shartini bekor qilmaydi.','cap capcheck qpair','tmpcap capun')
def mach(a,m,trigger,g,pre,delta,scope='queue',flow='queue',reverse=False,other='D'):
    action('machine',a,m,trigger,scope,pre,g,'qpair qstat pre predb cap capcheck qexec qtx tp csex qstop compdb',delta,'queue session schedule preflight',upd='Queue, tegishli hold, session va reja',hist='Manba amalning actor va vaqti',side='Slot va allowed_actions qayta hisoblanadi.',flow=flow,other=other,deny='Tanlangan orderning aktiv slotiga mos emas yoki boshqa ish joyni ushlab turibdi.',back='Slotning navbatdagi holati session yoki hold amaliga bog‘liq.',reverse=reverse)
mach('colour','idle>trial','Rang sinovi','pre_begin','Bo‘sh bosma apparat.','Print hold slotni oladi.','print','preflight')
mach('release_trial','trial>idle','Sinov failed/cancel yoki hold freeze','pre_rev','Oddiy failed/cancel. Freeze bilan bekor qilish maxsus control guard ostida.','Live hold va print_preflight tugaydi.','print','preflight control',True)
mach('start','idle,trial>working','Start','queue_first queue_control queue_scope capacity queue_tools','Trial faqat ayni order uchun passed. Yangi active run.','Slot ishga o‘tadi.')
mach('resume','idle>working','Resume','queue_first queue_scope capacity queue_control','Paused yoki roll_detached. Pending faqat requeued.','Boshqa aktiv order yo‘q. In_progress va tegishli run active.',flow='queue resume_temp')
mach('stop','working>idle','Pause, detach, handoff, temporary, freeze','queue_scope','Mos stop turi shartlari session satrlarida.','Ayni ish aktivlikdan chiqadi. Ochiq session qolishi mumkin.',flow='queue temporary')
mach('finish','working>idle','Complete yoki approved issue','queue_control','Faol ishning yakuni. Boshqa paused ishlar qolishi mumkin.','Queue slot bo‘shaydi. Issue schedule yo‘li farq qiladi.',flow='queue decision')
mach('cancel','working>idle','Cancel Start yoki oxirgi unused WIP return','cs_create','Yangi ishni to‘liq qaytarish imkoniyati bor.','Aktiv session olib tashlanadi. Oldingi reja tiklanadi.','worker','cs return_scan',True)
mach('re_pause','working>idle','Re-pause','rp_undo','Oxirgi davom.','Slot bo‘shaydi. Output yaratilmaydi.','worker','rp',True)
cover('machine.idle.colour machine.trial.release_trial machine.trial.start',vsx='prerun')
cover('machine.idle.start',vsx='tmpurgent caprun',ng='capdown')
cover('machine.working.start',n='qstartbusy')
cover('machine.idle.resume machine.working.stop',vsx='caprun tmpcycle tmpseq',g='tmpcap')
cover('machine.working.resume',n='qbusy tmpurgent')
cover('machine.working.finish',vx='caprun qflow')
cover('machine.working.cancel',vrsx='csok')
cover('machine.working.re_pause',vrsx='rprepeat')
pair('caprun','machine.idle.start machine.working.stop machine.idle.resume machine.working.finish')
pair('tmpurgent','machine.working.stop machine.idle.start machine.working.resume')
pair('prerun','machine.idle.colour machine.trial.release_trial machine.idle.colour machine.trial.start')
pair('csok','machine.idle.start machine.working.cancel machine.idle.start')
ent('downtime','Uskuna to‘xtash oralig‘i','id, canonical_apparatus_id','mini_apparatus_downtimes.active, starts_at, ends_at','Rejadagi tanaffus, apparatni xodim Pause qilishidan mustaqil. Vaqt yetib kelganda qayta hisoblanadi.','captypes capsvc capdb capddl','ID bilan upsert, o‘chirish uchun active=false. Vaqti o‘tgan faol yozuv ham joriy ishni to‘smaydi.','machine schedule')
sts('downtime',"""none Bu ID hali yo‘q.|capdb|absence
enabled active=true. Interval tashqarisida joriy claimni to‘smaydi.
disabled active=false. Interval saqlanadi.""",'captypes capdb')
facet('downtime','now','enabled','starts_at ≤ now < ends_at','Joriy Start, Resume va shu vaqtga reja cheklanadi.','cap capwin','capdown tmpdown')
guard('downtime','Valid canonical uskuna, 0 < starts_at < ends_at, trim qilingan sabab bo‘sh emas. Bo‘sh ID uchun server unix sekunddan ID beradi.','capsvc caphttp capdb','CapacityProfileInvalid')
for a,t in [('put','enabled'),('disable','disabled')]:
    action('downtime',a,'*>'+t,'capacity/downtime active='+str(a=='put').lower(),'mgr','Yangi yoki mavjud ID.','downtime','capsvc capdb caphttp','ID bo‘yicha INSERT ON CONFLICT UPDATE.','machine schedule',add='Yangi IDga downtime',upd='Apparat, vaqt, actor, sabab, active',hist='Editda created_at qayta yozilmaydi. Eski interval versiyasi alohida saqlanishi ko‘rinmadi.',side='Live va keyingi hisoblashlar.',flow='downtime',back='Ayni IDda active va intervalni tahrirlash.',reverse=a=='disable')
cover('downtime.none.put',vx='capalt capdown caplevel tmpdown')

ent('schedule','Uskuna rezervi','reservation_id va UNIQUE idempotency_key','mini_apparatus_schedule_reservations, status va [starts_at,ends_at)','planned/active interval joy oladi. Paused vaqtincha bo‘sh. Rejasiz active session rejalovchi ichida virtual active-session:* sifatida qo‘shiladi.','captypes capddl capddl2 capwin sstat','Plan → active ↔ paused → completed. Faqat planned cancel qilinadi. Reopen completedni pausedga qaytarishi mumkin.','machine downtime queue order session')
sts('schedule',"""none ID yo‘q. Rejasiz ijro mumkin.|capwin|absence
planned Reja tasdiqlangan, reserved_duration_minutes yozilgan.
active Ijro bilan faollashtirilgan. Interval saqlangan.
paused Pauza yoki freeze, interval saqlangan, qayta berilishi mumkin.
completed Yakunlangan. Alohida reactivation istisno.
cancelled Rejadagi joy qaytarilgan. Keyingi Start buni active qilmaydi.|captypes sstat capdb|stored|IMPLEMENTED|row""",'captypes capddl2 sstat')
facet('schedule','virtual','none','Active run va o‘sha apparat/order uchun active rezerv yo‘q','Rejalovchi started_at.max(60) dan i64::MAX gacha virtual bandlik qo‘shadi. Persist qilinmaydi.','capwin capdb','caplive')
guard('schedule','IDlar valid, duration 1..43200 daqiqa, earliest>0, latest bo‘lsa undan keyin, key 1–200 bayt. Birlamchi va nomzod mapda, capability level yetarli. ceil(100×duration/efficiency)+setup+cleanup, ish oynasi va bo‘sh slot. Eng erta vaqt, teng bo‘lsa nomzod tartibi.','capsvc capwin captypes capdb','ScheduleInputInvalid / MoveNotAllowed / CapabilityNotSupported / CapacityConflict / CapacityNoWorkingWindow','capok capalt caplevel caproute capun')
guard('planned','Mavjud rezerv FOR UPDATE ostida aynan planned.','capdb','ScheduleReservationLocked / ScheduleReservationNotFound','capcancel pgreserve')
guard('sched_match','Order va canonical apparat mos barcha interval yozuvlari uchun ruxsat etilgan status. Mavjud bo‘lmasa yangi row avtomatik yaratilmaydi.','sstat qstop qtx','Ruxsat etilmagan rezervga UPDATE ta’sir qilmaydi. Asosiy buyruq alohida.','caprun tmpint tmpcancel')
action('schedule','plan','none>planned','Schedule','mgr','Canonical uskuna route ichida, order va profil mavjud.','schedule','capsvc caphttp capwin capdb','Planned interval saqlanadi.','order machine downtime',add='mini_apparatus_schedule_reservations',hist='Key, source, reason, actor, vaqt va requirements.',side='Band oynalar o‘zgaradi. Queue tartibini yozmaydi.',flow='schedule',other='-',back='Planned ni cancel, keyin yangi key.',replay='Replay order va stored apparatni kiruvchi asosiy apparatga solishtiradi. Alternative farq qilishi mumkin.')
action('schedule','cancel','planned>cancelled','Schedule cancel','mgr','Qulf ostida reja hali ishga tushmagan.','planned','capdb caphttp capsvc','status cancelled.','machine',upd='Actor va ixtiyoriy reason qo‘shimchasi',hist='Interval qoladi.',side='Planner yangi bandlikni hisoblaydi.',flow='schedule_cancel',other='D',deny='Planned mavjud bo‘lishi shart.',reverse=True,back='Yangi key bilan yangi rezerv.')
for a,m,trg,rule,g,f,r in [
('activate','planned,paused,active>active','Start / Resume, Merge yoki RollComplete','Start yoki Resume uchun claim alohida. Merge/RollComplete ishlayotgan orderda active statusni saqlashi mumkin.','sched_match','queue resume_temp','sstat qstop'),
('pause','active,paused>paused','Pause / detach / freeze / temporary / re-pause','Barcha active intervallar bo‘shaydi.','sched_match','queue temporary rp','sstat qstop tpdb rpdb'),
('finish','planned,active,paused,completed>completed','Complete yoki Reclose','Oddiy Complete va reclose. Issue approval alohida yo‘l.','sched_match','queue reclose','sstat qstop reclose'),
('reopen','completed>paused','Reactivation','Mos order va uskunaning completed interval yozuvlari.','re_select','reopen','reexec rsettle'),
('restore','active>planned:plan active>paused:pause','Cancel Start','Checkpointning before.status maydoni planned yoki paused bo‘lganda tegishli tarmoq.','cs_undo','cs return_scan','csc csex'),
('transfer','paused>=','Apparatus transfer','Apparat o‘zgaradi, vaqt oynasi saqlanadi.','transfer','transfer','capmove transfer')]:
    action('schedule',a,m,trg,'derived',rule,g,r+' capdb','Intervalni statusga muvofiq yangilash.','queue machine session',upd='Mos rezervlar status, actor yoki apparat',hist='Oldingi intervallar qoladi. Asosiy amal eventi orqali bog‘lanadi.',side='Band vaqtlar va Resume sharti qayta hisoblanadi.',flow=f,other='-',reverse=a in ['reopen','restore'],back='Alohida queue, checkpoint yoki reactivation amaliga bog‘liq.')
cover('schedule.none.plan',vsx='capok capalt capun capid caprun caplive',ng='caproute caplevel',d='capok')
cover('schedule.planned.cancel',vrx='capcancel pgreserve')
cover('schedule.planned.activate schedule.active.pause schedule.paused.activate schedule.active.finish',vsx='caprun')
cover('schedule.active.pause',vx='tmpint')
cover('schedule.paused.activate',ng='tmpcap pgblock')
cover('schedule.completed.reopen',vxr='reok')
pair('caprun','schedule.none.plan schedule.planned.activate schedule.active.pause schedule.paused.activate schedule.active.finish')
pair('capcancel','schedule.none.plan schedule.planned.cancel')
link('schedule','machine','Reservation yoki Resume','Rejalovchi interval bo‘yicha, claim hozir va qayta olinadigan paused kesimda tekshiradi.','capwin cap capcheck','tmpcap capok')
link('downtime','machine','Faol interval','Claim blok, avtomatik stop yozuvi yo‘q.','cap capdb capsvc','capdown')
inv('capacity','Faol downtime yoki vaqt oynasi sababli yangi claim ochilmaydi. Paused intervalni qayta olishda yangi overlap qayta tekshiriladi.','schedule machine downtime queue','schedule.*.plan queue.*.start queue.*.resume queue.*.resume_temp','ExecutionCapacity va validate_claim_tx, planning uchun find_schedule_slot.','Execution hozirgi orderlar to‘plamini sanaydi. Planner interval to‘qnashuvlar sonini oladi. Turli oynalar bir xil natija berishi kafolatlanmaydi.','cap capcheck capwin capdb','tmpcap capdown tmpdown caplive pgblock','Chegarada end == start, ikkita turli qisqa intervalni kesadigan uzun reja va ikki slot.')
rev('schedule','Reja vaqtni band qiladi.','Cancel planned intervalni bo‘shatadi.','Cancelled row, key va reason saqlanadi, run yo‘qolmaydi.','Active yoki paused ni schedule cancel bilan yechib bo‘lmaydi.','Cancelledga yangi cancel locked. Reja keyini qayta ishlatish avvalgi yozuvni qaytarishi mumkin.','capdb capsvc sstat','capcancel pgreserve tmpcancel')
scenario('slots','Plan → Start → Pause → Resume → Complete','schedule.none.plan schedule.planned.activate schedule.active.pause schedule.paused.activate schedule.active.finish','Plan uchun joy, Resume uchun qayta sig‘im shart. Paused da vaqt boshqaga berilishi mumkin.','Interval ID va vaqtlar qoladi.','Completed interval joy olmaydi.','capwin cap sstat qstop','caprun','',True,True,'tmpcap tmpint')
finding('alt_retry','P2','Muqobil uskuna tanlansa aynan bir xil schedule so‘rovi takrorida konflikt','P asosiy uskuna vaqtincha band, A mapdagi muqobil. Bitta key bilan P va [A] ni ikki marta so‘rash.','Birinchisi A ni saqlaydi. Replay mavjud.apparatus_id ni P bilan taqqoslaydi va ScheduleIdempotencyConflict qaytaradi.','Asosiy uskuna tanlangan holatdagi idempotency bilan bir xil retry kutiladi.','Aloqa uzilgandan so‘ng yaratilgan rezerv xato bo‘lib ko‘rinadi. Boshqa key yangi interval yaratishi mumkin.','capsvc capwin capdb','capalt capok')
spec('alt_retry','TEST-CAPALT dagi P band va A bo‘sh.','Xuddi shu parametr va key bilan ikki marta plan.','Joriy kodda ikkinchisi conflict. Bitta reservation qolishini va bir xil javob talabi tasdiqlansa retry bir xil ID qaytarishini tekshirish.','schedule.none.plan','capsvc capdb','P2')
