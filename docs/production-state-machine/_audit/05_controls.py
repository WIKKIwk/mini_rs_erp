ent('stage','Mantiqiy ishlab chiqarish bosqichi','order_id × alternative_group_id yoki node_id, bajargan uskunalar kesimida','StageWorkStatus va WorkControl session, event, queue va WIP dan qayta hisoblanadi. _work_report payload va submission ketma-ketligi','Bitta operationga alternativ apparatlar kiradi. Takror ishlatilgan apparatning bitta queue qatori ikki operation yakuniga dalil bo‘lmaydi. Holatlar o‘zaro ajratilgan proyeksiya.','stage oauto otx','Hali to‘liq emas → kirim yoki hisobot → predecessorlar bilan yopiladi. Yangi kirim yoki premature correction bo‘lsa hisob qaytishi mumkin.','queue order wip session output')
sts('stage',"""open !completed, !has_available_input, astatka_required_apparatuses bo‘sh. Boshlanmagan, ishlayotgan, kirim band yoki upstream kutilayotgan bo‘lishi mumkin.
input !completed va has_available_input. Yakun uchun promptlar vaqtincha tozalanadi.
report !completed va astatka_required_apparatuses bo‘sh emas. Yangi bo‘sh input yo‘q va upstream yopiq.
done completed=true. Mahalliy ish, input va oldingi bosqichlar talabdan o‘tgan.""",'stage','derived')
facet('stage','upstream_wait','open input','!upstream_closed','Peer o‘z ishini tugatsa ham butun operation ochiq. Confirmed flexo selection yangi bosma natijalarini kutmaydi.','stage','stup stlate')
facet('stage','local','open report done','Oxirgi session completed, hisobot yoki approved issue, has_available_input=false','local_completed. Boshqa uskuna tugashini talab qilmaydi.','stage','stlocal streport')
facet('stage','manual','open report input done','Oxirgi session completed','astatka_available. Prompt shart emas. Yangi ishda oldingi report qayta ishlatilmaydi.','stage','stavail stnew')
guard('stage_input','Outstanding input birinchi target node, keyin source node yo‘li, so‘ng apparatus fallback bilan aynan operationga bog‘lanadi. Available bo‘lsa required ro‘yxati tozalanadi.','stage','Kirim stage ni ochiq saqlaydi.','stin stavail')
guard('stage_report','Har apparatda (started_at_unix, session_id) bo‘yicha so‘nggi session. Work protocol qatnashchisi uchun report yoki completed_with_issue. Oxirgi report submission tartibida.','stage','Ochiq qoladi, upstream va available ruxsat bersa prompt.','stnew stissue stlate stlocal')
def sta(a,m,trigger,rule,g,dep,test=''):
    action('stage',a,m,trigger,'derived',rule,g,'stage otx oauto','StageWorkStatus qayta hisoblanadi. O‘z jadvali yo‘q.',dep,upd='Manba amal yozuvlari. Zaruratda lifecycle proyeksiyasi.',hist='Stage va session dalillari bo‘yicha qayta hisob.',side='local_completed, astatka_available, last_worker va order status.',flow='queue astatka',back='Keyingi dalil proyeksiyani almashtiradi.',other='-')
sta('offer','open,report,done>input input>=','Mos bo‘sh kirim paydo bo‘lishi','Kirim haqiqatan shu targetga outstanding va available. Terminal orderga yangi kirim yaratish huquqini anglatmaydi.','stage_input','wip order')
sta('claim','input>open input>=:more','Kirimni olish','Oxirgi bo‘sh kirim olinsa open, qolsa more. In_use hali outstanding.','stage_input queue_input','wip session')
sta('prompt','open,input>report report>=','Yakuniy hisobot talab qilinishi','Upstream yopildi, available yo‘q, kamida bir qatnashchining hisoboti yetishmaydi.','stage_report stage_input','session order')
sta('settle','open,input,report>done','Oxirgi shart bajarilishi','Hamma qatnashgan apparatlar va upstream yopildi. Eski bitta operationda queue/event fallback, o‘chirilgan flexo uchun idle_history istisnosi bor.','stage_done stage_report','session order wip')
sta('continue','report,done>open open>=','Yangi ochiq ish','Boshqa available va required qolmagan. Oxirgi run endi completed emas. Yangi mos kirim yoki reactivation kerak.','stage_report','session order')
cover('stage.open.prompt',vx='stlate')
cover('stage.open.settle',vx='stup stunused',ng='stpeer stin stissue')
cover('stage.report.settle',v='streport')
cover('stage.open.offer',v='stavail')
cover('stage.done.continue',h='stnew')
ent('control','Buyurtma va bosqich nazorati','order_id yoki (order_id, canonical_apparatus_id, stage_node_id)','mini_order_control_states, mini_stage_order_controls.record_json','Global hold lokal holatdan ustun. Bir apparat boshqa occurrence ustida bo‘lsa lokal hold o‘sha ochiq ishning navbatini almashtirmaydi.','control local controldb ctrdb','Active → so‘ralgan yoki darhol muzlagan → cancel yoki unfreeze → active. Erta yopish sababli muzlagan bo‘lsa qaytmaydi.','order queue session freeze_request preflight')
sts('control',"""active State active yoki yozuv yo‘q. Avvalgi release request tarixda qolishi mumkin.|control local
freeze_requested Operatorning safe stopini kutadi. Qisman to‘xtash ham shu holat.|controlsvc local ctrdb
frozen Target(lar) to‘xtagan. early_close bilan qaytarilmaydi.|control controldb""")
facet('control','early','freeze_requested frozen','early_close.comment va actor bor, closed_at_unix so‘rov vaqtida null, tugagach to‘ldiriladi','Izoh bir marta, cancel_freeze va unfreeze yopiq. Faqat global.','earlyddl controlsvc controldb','earlynote earlyrun')
facet('control','local','active freeze_requested frozen','stage_node_id bo‘sh emas va canonical apparatus mos','Global active bo‘lgandagina o‘z occurrence uchun ishlaydi.','local ctrdb','sclocal screpeat')
guard('ctrl_target','Active target, sinov yoki bir nechta ishdan iborat global scope. Lokal hold uchun work node map ichida ayni apparat bilan bo‘lishi kerak.','controlsvc local ctrdb','OrderFreezeTargetNotFound / OrderControlActionNotAllowed','freezeg scmulti screpeat')
def ctl(a,m,trigger,rule,g,mutation,scope='mgr',undo='',f='control',reverse=False,replay=''):
    action('control',a,m,trigger,scope,rule,g,'controlsvc local control ctrdb controldb ctrhttp ctrrestore qstop',mutation,'order freeze_request queue session preflight',add='Yangi request bo‘lsa ID va target. Target worker bo‘lsa chat outbox.',upd='Global yoki stage control, request va tegishli hold/session/queue',hist='Actor, request, vaqt va izoh. Erta yopishda lifecycle event.',side='Keyingi queue huquqlari va freeze notification.',back=undo,flow=f,other='D',deny='Kutilgan control state va so‘rovga mos emas.',reverse=reverse,replay=replay)
ctl('freeze','active>freeze_requested','freeze, ish faol','Global yoki stage target xavfsiz to‘xtashi kerak. Passed preflight alohida yakunlanishi mumkin.','ctrl_scope ctrl_target','request pending. Operator hali ishlayotgan bo‘lishi mumkin.',undo='Erta yopishsiz cancel_freeze.')
ctl('freeze_now','active>frozen','freeze, faol ish yo‘q','Tegishli jarayon to‘xtagan yoki bo‘sh. Paused va detached yozuvlar mos ravishda to‘xtatiladi.','ctrl_scope direct_freeze','Frozen request, mos bo‘lsa frozen queue va session.',undo='unfreeze')
ctl('issue','active>frozen','Operator freeze_with_issue','Operator izohi va faol ish. Boshqa stage ishlashiga ta’sir scope bilan cheklangan.','freeze queue_control','Muammo bilan safe stop, stage hold.','queue','unfreeze','queue')
ctl('stop','freeze_requested>frozen','Oxirgi safe stop','Yakuniy target ham xavfsiz to‘xtadi.','freeze ctrl_last','Frozen vaqt va hold, early_close bo‘lsa order cancelled.','queue','Erta yopishsiz unfreeze.','queue preflight')
ctl('partial','freeze_requested>=','Oraliq safe stop','Ko‘p targetli global so‘rovda boshqa faol ish bor.','freeze ctrl_target','Qolganlar uchun pending. Faqat shu target to‘xtaydi.','queue','cancel_freeze yoki qolganlar safe stop.','queue preflight')
ctl('cancel','freeze_requested>active','cancel_freeze','Erta yopishsiz. Lokal bo‘lsa global active.','ctrl_release','So‘rov cancelled. Oldin to‘xtagan qismi requeue qilinadi.','mgr','Yangi freeze boshqa request ID oladi.',reverse=True)
ctl('unfreeze','frozen>active','unfreeze','Erta yopishsiz. Hold mos, avvalgi requestsiz recovery ham bor.','ctrl_release requeue','So‘rov unfrozen. Chindan frozen ishlar pending + paused tail. Alohida local hold saqlanadi.','mgr','Qayta freeze mumkin.',reverse=True)
ctl('early','active>freeze_requested freeze_requested>=','close_early, safe stop kerak','Global, yangi pending yoki pending so‘rovni izoh bilan kuchaytirish.','close_early ctrl_target','Sabab yoziladi, closed_at_unix bo‘sh. Operator to‘xtashni tugatadi.',replay='Ayni izohga avvalgi javob.')
ctl('early_now','active>frozen frozen>=','close_early, ish to‘xtagan','Global, yangi direct freeze yoki avval muzlagan orderga sabab.','close_early ctrl_last','Sabab va yopish vaqti, lifecycle cancelled.',replay='Ayni izohga avvalgi javob.')
ent('freeze_request','To‘xtatish so‘rovi','request_id, stage_node_id hamda nullable canonical_target_apparatus_id','mini_order_freeze_requests, mini_order_freeze_chat_outbox','Bir xil so‘rov statusi idempotent SQL yozuvini qabul qiladi. HTTP freeze takrori alohida. Scope bir ishni yoki bir nechta targetni qamraydi.','controldb ctrdb control','Pending → frozen → unfrozen yoki pending → cancelled. Direct freeze va eski holdsiz request tiklanishi mavjud.','control queue session')
sts('freeze_request',"""none ID hali yozilmagan.|controldb|absence
pending status=pending. Bir yoki ko‘p safe stop kerak.
frozen status=frozen. Release faqat early_close bo‘lmaganda.
cancelled status=cancelled. Xuddi shu status bilan SQL replay.|controldb|stored|IMPLEMENTED|row
unfrozen status=unfrozen. Xuddi shu status bilan SQL replay.|controldb|stored|IMPLEMENTED|row""",'controldb control')
guard('freeze_cas','Request ID, joriy scope state va status jufti ruxsat etilgan. Bir xil statusni upsert qilish SQL darajada mumkin. Cancel va unfreeze HTTP qayta chaqiruvi expected state talab qiladi.','controldb ctrdb','OrderControlActionNotAllowed','freezelate')
for a,m,trigger,rule,g,scope_,undo in [
('ask','none>pending','freeze / close_early','Yangi request. Faol ishni xavfsiz to‘xtatish.','ctrl_target','mgr',False),('direct','none>frozen','Darhol freeze','Pending talab qilinmadi.','direct_freeze','mgr',False),('stop','pending>frozen','Yakuniy stop','Barcha tegishli ishlar to‘xtadi.','freeze ctrl_last','queue',False),('cancel','pending>cancelled','cancel_freeze','Pending bo‘lishi kerak.','ctrl_release','mgr',True),('release','frozen>unfrozen','unfreeze','Frozen hold yechildi.','ctrl_release','mgr',True),('recovery','none>unfrozen','Eski request yo‘q','Global frozen yozuv uchun recovery request quriladi.','ctrl_release','mgr',True)]:
    action('freeze_request',a,m,trigger,scope_,rule,'freeze_cas '+g,'controlsvc ctrdb local controldb','So‘rov statusi va transitioned_at_unix.','control queue',add='Yangi bo‘lsa request va targetga qarab chat outbox',upd='Request va control',hist='Request ID va actor',flow='queue preflight' if a=='stop' else 'control',other='D',deny='Bu statusdan shu ID bilan yangi yo‘nalish save_freeze_request_tx ro‘yxatiga kirmaydi.',replay='Bir xil status upserti alohida. Request level retry kafolati emas.',reverse=undo)
cover('control.active.freeze freeze_request.none.ask',vsx='freeze scmulti sccancel freezelate',g='screpeat')
cover('control.active.freeze_now freeze_request.none.direct',vsx='freezep freezed freezenew')
cover('control.active.issue',vsx='scissue freezeissue')
cover('control.freeze_requested.stop freeze_request.pending.stop',vsx='freeze freezew scmulti',ng='freezeb freezelate')
cover('control.freeze_requested.partial',vsx='scmulti sccancel')
cover('control.freeze_requested.cancel freeze_request.pending.cancel',vrsx='freezelate sccancel',ng='earlynote')
cover('control.frozen.unfreeze freeze_request.frozen.release',vrsx='freezep freezed sclocal',ng='early')
cover('control.active.early',vsx='earlyrun')
cover('control.freeze_requested.early',vsxh='earlynote')
cover('control.active.early_now',vsxh='early',d='early')
cover('control.frozen.early_now',vsxh='earlyf')
pair('scmulti','control.active.freeze control.freeze_requested.partial control.freeze_requested.stop')
pair('sccancel','control.active.freeze control.freeze_requested.partial control.freeze_requested.cancel')
pair('freezed','control.active.freeze_now control.frozen.unfreeze control.active.freeze_now')
pair('freezelate','freeze_request.none.ask freeze_request.pending.cancel')
pair('freezep','freeze_request.none.direct freeze_request.frozen.release')
ent('request','Muammo bilan yakunlash so‘rovi','mini_queue_action_events.event_id, order × apparat','action=complete, payload_json.completion_request=true. completion_request_status yo‘qligi pending.','Oddiy muvaffaqiyatli Complete dan alohida. So‘rovda stage/session identifikatori qayta qaror sharti emas. Tasdiqlash va rad etishning PG yozuvlari farq qiladi.','comp compdb ordreq decision qcas','Nol yoki izohli yetishmovchilik → pending → approved yoki rejected. Javobdan keyin yangi hodisa alohida ID oladi.','queue session order schedule material')
sts('request',"""none Shu ID bo‘yicha so‘rov yo‘q.|comp|absence
pending Flag true va COALESCE(status,pending)=pending. Ro‘yxatda description bo‘sh bo‘lmaydi.
approved completion_request_status=approved, decision_event_id bor.|compdb ordreq|stored|IMPLEMENTED|row
rejected completion_request_status=rejected, decision_event_id bor.|compdb ordreq|stored|IMPLEMENTED|row""",'compdb')
action('request','submit','none>pending pending>D','Izoh bilan Complete','queue','Faol ish, izoh to‘liq, qaror kerak.','request_issue queue_scope','comp qplan qcas','Queue o‘zgarmaydi. Bitta pending so‘rov paydo bo‘ladi.','session queue',add='mini_queue_action_events, description, zero_metric_codes va qaytgan bo‘yoq hisobi',hist='So‘rov egasi va vaqt',side='Live, qaror kutadi.',flow='queue',back='Rad etilsa ish davom etadi.',other='-',deny='Aynan shu apparat va orderda parallel pending taqiqlangan.')
for a,target in [('approve','approved'),('reject','rejected')]:
    ok=a=='approve'
    action('request',a,'pending>'+target,'completion-request-decision '+a,'mgr','Pending event topiladi. '+('Global/lokal active.' if ok else 'Reject uchun active control alohida tekshirilmaydi.'),'decision_open','comp compdb ordreq decision','Qaror, actor, vaqt va xabar original payloadga qo‘shiladi. '+('Completed queue. Joriy session topilsa completed_with_issue=true.' if ok else 'Queue va session qoladi.'),'session queue order material schedule',add='Complete decision event va mavjud bo‘lsa paint report' if ok else '—',upd='Request payload'+(', queue, ixtiyoriy session, map lifecycle va stock' if ok else ''),hist='description va decision_event_id',side='Ijrochiga qaror va live.'+(' Zaruratda stock fallback keyin bajariladi.' if ok else ''),flow='decision',other='D',deny='Yangi qaror uchun pending event talab qilinadi.',replay='Store bir xil decision IDni taniydi. Service pending bo‘lmasa qayta qaror bermaydi.')
both('approve','in_progress>completed','active>completed','Manager approve','So‘rov pending. Queue active, session topilsa joriy run tugatiladi.','decision_open','comp compdb decision','Manager Complete yozadi. Issue reason va raw settlement. Oddiy qtx dan farqli yo‘l.','request order material schedule',scope='mgr',f='decision',add='Approval Complete event, mavjud bo‘lsa paint request',upd='Request, queue, run topilsa, stock, lifecycle',hist='So‘rov va qaror alohida dalil.',back='Issue bilan yopilgan ish premature reopen uchun mos emas.')
cover('request.none.submit',vs='request request0 approve reject',ng='request0')
cover('request.pending.approve queue.in_progress.approve session.active.approve',vsxa='approve')
cover('request.pending.reject',vsa='reject')
pair('approve','request.none.submit request.pending.approve')
pair('reject','request.none.submit request.pending.reject')
pair('approve','queue.in_progress.request_complete queue.in_progress.approve')
