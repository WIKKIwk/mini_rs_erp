ref('order','c:types/lifecycle','ProductionOrderLifecycleStatus','can_automatically_transition_to','is_terminal_for_material_assignment','ProductionOrderOperationalStatus','transition_to')
ref('orddl','g:77',(1,29))
ref('oauto','s:closed_orders','derive_production_order_lifecycle_with_stage_events','derive_production_order_operational_status')
ref('odetail','s:progress_status','has_consistent_action_status','flow_status_for_batch','derive_order_flow_and_stock_status','from_persisted_projection','work_status_for_order')
ref('otx','p:lifecycle','refresh_recorded_rezka_output_tx','refresh_production_order_lifecycle_tx',(280,331),(366,408),(426,453))
ref('archive','c:catalog/service_parts/next_order_number','closed_order_detail','closed_orders_read',160,182)
ref('stage','c:stage_execution','stamp_work_report','work_control_projected',(210,240),(261,303),(340,370),(388,423))
ref('control','c:types/control','OrderControlState','OrderFreezeRequestStatus','OrderControlRecord')
ref('controlsvc','c:order_control/service','request_order_stop','request_order_early_close','transition_order_control','delete_order')
ref('local','c:order_control/scoped','request_stage_freeze','cancel_stage_freeze_request','unfreeze_stage','transition_stage_control')
ref('controldb','p:order_control/helpers_parts/save_order_control_state_tx','save_order_control_state_tx','apply_early_close_tx','validate_freeze_transition','save_freeze_request_tx')
ref('earlyddl','g:130',(1,26))
ref('decision','h:completion_parts/send_production_map_live_message',(94,156))
ref('compdb','p:completion/requests','load_completion_requests','load_completion_request_by_event_id','resolve_completion_request_decision',(239,326))
ref('runwrite','p:progress/helpers',(82,154))
ref('ordreq','c:types/completion','CompletionRequestDecision','CompletionRequestNotification')
ref('cdoc','z:premature-completion-reactivation.md',1)
ref('qprojection','c:tests/service_flow',6624,6726,6797)
group('c:stage_execution_tests',"""stpeer 80 Birinchi yakunlagan peer faol ikkinchisini yopmaydi.
stunused 69 Hech ishlamagan alternative shart emas.
stissue 92 Tasdiqlangan issue uchun output report talab qilinmaydi, faol peer hali ochiq.
stlate 114 Upstream yopilgandan keyin hisobot yetishmayotgan worker aniqlanadi.
stup 135 Oxirgi upstream yopilsa hisobotli downstream avtomatik yopiladi.
stin 151 Outstanding input butun stage ni yopishga to‘sqinlik qiladi.
stavail 165 Kelgan inputda avtomatik eslatma kutiladi, manual hisobot bor.
stnew 188 Keyingi ish avvalgi reportni o‘chirmaydi, joriy yakunga o‘tmaydi.
stlocal 208 Local completed uchun peer va upstream to‘siq emas, available input to‘siq.
streport 228 O‘z yakuni uchun report qabul qilingan bo‘lishi kerak.""")
group('s:closed_orders_tests',"""olife 142 Barcha operationlar yopilgandagina production_completed.
orep 190 Bir apparat ikki marta ishlatilsa har bir occurrence yakunlanadi.
ooper 247 Detached paused dan ustun. Issue count terminalda. Waiting input talqini.""")
tst('onoreg','c:types/lifecycle','automatic_lifecycle_transitions_never_regress_or_leave_terminal_states','Automatic o‘tishlar in_progress → released va terminaldan ortga o‘tishni taqiqlaydi.')
tst('oend','c:tests/service_flow',6624,'Order status, work, flow, issue count va free_wip proyeksiyasi.','memory')
group('t:scoped_freeze',"""scissue 262 Faqat target stage, boshqa 10 sog‘lom rulon ishlatiladi.
sclocal 424 Global va lokal stop mustaqil yashaydi.
scmulti 520 Bir nechta running stage ning hammasi safe stop berishi shart.
sccancel 585 Bir safe stopdan so‘ng global cancel faqat to‘xtagan ishni tiklaydi.
screpeat 657 Takrorlangan stage bir-biriga aralashmaydi.
scpg 755 PG restartdan so‘ng alohida lokal hold saqlanadi.""",'integration')
ent('order','Ishlab chiqarish buyurtmasi','mini_production_maps.id = order_id','mini_production_maps.lifecycle_status, lifecycle_version, completion_outcome, *_at. mini_production_order_lifecycle_events','Released hayot sikli va operatsion ko‘rinish mustaqil. Yopiq ro‘yxat statusni o‘zgartirmasdan xarita, log va reportdan tuziladi.','order orddl otx archive','Map bilan released. Ish dalili in_progress. Hamma tegishli operation va reportlar tugagach production_completed. Maxsus qayta ochish istisno. close_early yakuni cancelled.','map stage queue session control request')
sts('order',"""absent IDga order yozuvi yo‘q.|orddl controlsvc|absence
released lifecycle_status=released, completion va closed vaqti yo‘q.|order orddl
in_progress Ish boshlangan. Cancel Start yoki queue pending bo‘lishi avtomatik regressiya emas.|order otx oauto
production_completed Barcha zarur ish tugagan. production_completed_at va completion_outcome bor. Material uchun terminal.|order otx stage
closed DB va Rust tan oladi. Faol yo‘lda bu qiymatni tayinlaydigan mustaqil command topilmadi.|order orddl archive|stored|IMPLEMENTED|writer_unknown
cancelled Erta yopish yakuni, alohida early_close tarixi.|controldb earlyddl archive|stored|IMPLEMENTED|terminal""")
guard('order_auto','Released → in_progress yoki production_completed. In_progress → production_completed. Avtomatik hisob terminaldan chiqolmaydi.','order otx oauto','Oldingi status saqlanadi.','onoreg olife orep')
guard('stage_done','Stage bo‘yicha eng so‘nggi runlar completed, majburiy hisobotlar bor, outstanding input qolmagan va oldingi operationlar yopilgan. Foydalanilmagan alternative talab qilinmaydi.','stage oauto otx','Mahalliy tugash saqlanishi mumkin, butun stage ochiq.','stpeer stunused stin stlate stup')
guard('close_early','Butun order, izoh 1–2000 belgi. Terminalga aylanmagan. Bir xil izoh qayta tan olinadi. Yozilgan sabab o‘zgarmaydi.','ctrhttp controlsvc controldb earlyddl','OrderAlreadyCompleted / OrderControlActionNotAllowed / early_close_comment_required_or_too_long','early earlynote earlyrun')
guard('ctrl_scope','Global scope apparat va stage olmasin. Lokal scope uchun global active, aniq uskuna va yagona occurrence. Terminal orderni qayta muzlatib bo‘lmaydi.','ctrhttp local controlsvc ctrdb','order_control_scope_invalid / OrderAlreadyCompleted / OrderControlActionNotAllowed','screpeat sclocal')
guard('ctrl_last','Eng oxirgi faol session, in_progress yoki print_preflight queue va held/running sinov qolmasligi kerak. Lokal hold faqat o‘z targetiga qaraydi.','ctrdb controldb qstop','Global freeze_requested qoladi yoki stale yozuv rad.','scmulti sccancel freezeg')
guard('ctrl_release','Kutilgan state va request mos. early_close borida bekor qilish ham, unfreeze ham yo‘q. Global yechilganda alohida stage hold saqlanadi.','controlsvc local controldb ctrfreeze earlyddl','OrderControlActionNotAllowed / OrderFreezeRequestMismatch','sclocal freezelate early')
guard('order_delete','Erta yopish tarixi, started/ish logi, birinchi bosqich nomzodlari navbati boshi, xomashyo biriktirmasi yoki opening WIP bo‘lsa o‘chmaydi.','controlsvc','OrderDeleteBlocked, barcha sabablar qaytadi.','del delhead delmat delop')
guard('decision_open','Request ID pending, shu order/apparat queue in_progress. Approve uchun qo‘shimcha active control. Qaror yozilishi pending yoki ayni qaror ID ga solishtiriladi.','comp compdb decision','QueueActionNotAllowed / OrderFreezeRequested / OrderFrozen','approve reject')
action('order','release','absent>released','Buyurtmali xaritani yaratish','mgr','Haqiqiy order, yaroqli xarita.','map_create','mapwrite orddl order','Yangi map ID, lifecycle released.','map queue',add='mini_production_maps, node/edge va yaratuvchi yoki receipt',side='Xarita bo‘yicha navbat ko‘rinadi.',flow='create',back='Faqat xavfsiz bo‘sh orderni delete.',other='-')
action('order','begin','released>in_progress','Ish dalilini hisoblash','derived','Oddiy Start yoki stage eventlari. Faqat preflightning o‘zi queue orqali started qilmaydi.','order_auto','order oauto otx stage','lifecycle_status, version++, lifecycle_changed_at.','queue session stage',add='mini_production_order_lifecycle_events',upd='mini_production_maps',hist='Manba event va sabab',flow='queue',back='Avtomatik released ga qaytmaydi.',other='-')
action('order','finish','released,in_progress>production_completed','Barcha bosqichlar yopilishi','derived','Protocol bo‘lsa stage_work_statuses, aks holda oddiy queue yoki takrorlangan va alternativ stage history.','order_auto stage_done','order otx stage oauto','production_completed_at va normal / with_issue outcome.','queue stage output',add='Lifecycle event',upd='Map version, status, operational va flow',hist='Hisobot ketma-ketligi va actorlar saqlanadi.',side='Closed ro‘yxat uchun nomzod. Material biriktirish yopiladi.',flow='queue decision astatka',back='Faqat alohida isbotlangan premature correction.',other='-')
action('order','reopen','production_completed>in_progress in_progress>=','Premature completion tuzatish','worker','Haqiqiy final stage completed bo‘lmasligi kerak. In_progress da status o‘zgarishisiz davom ochilishi mumkin.','re_select re_resource','reprep reexec otx','production_completed bo‘lsa completion vaqtini bo‘shatadi va lifecycle_version oshadi. Qayta hisoblaydi.','session queue wip',add='Yangi run, holat tushsa lifecycle event',upd='Map, queue, WIP va tegishli stock',hist='premature_completion_reactivated',reverse=True,back='Reclose yoki ishni yakunlash.',flow='reopen',other='D',deny='Yangi davomga yopiq/bekor order yoki completed tayanchsiz ish mos emas.')
action('order','early_close','released,in_progress>cancelled','close_early yakuni','mgr','Barcha zarur to‘xtashlar yakunlanganda. Ish ochiq bo‘lsa avval freeze_requested.','close_early ctrl_last','earlyddl ctrhttp controlsvc controldb ctrdb','lifecycle cancelled, outcome with_issue, frozen control va yopish vaqti.','control queue session',add='early-close lifecycle event',upd='Map va order control. Faol ishlar oldin stop oladi.',hist='Sabab, ega, vaqt va oldingi natija saqlanadi.',side='Arxivda ko‘rsatilishi mumkin.',back='Early close ni olib tashlash yo‘q.',flow='control',replay='O‘sha izohli qayta so‘rov saqlangan javobni oladi.',other='D',deny='Yangi early close terminal yoki yo‘q order uchun rad.')
action('order','delete','released>absent','Order-control delete','mgr','Hali ish dalili yo‘q, to‘siqlarning hammasi bo‘sh.','order_delete','controlsvc ctrhttp','Order xaritasi o‘chiriladi.','map queue',delete='Tegishli order yozuvi',hist='Ishlangan tarixni tozalash bu yo‘l orqali ruxsat etilmaydi.',flow='control',other='?',back='UI orqali undo topilmadi.')
action('order','archive','production_completed,closed,cancelled>=','Closed-orders / closed-order o‘qish','derived','zakaz- prefix, compile va completion dalillari, yoki early_close.','order_archive','archive order','Read-only, alohida archived status yozilmaydi.','stage session',hist='Loglar, yakunlovchi report, early_close va detailda progress.',side='Yopiq ro‘yxat yoki detail.',flow='archive',other='-',back='Mutatsiya emas.')
guard('order_archive','Terminal guruh, haqiqiy zakaz- ID va kompilyatsiyadan o‘tgan xarita. Yakunlash dalillari read modelda tanlanadi.','archive','Yozuv tanlanmaydi yoki detail None.','early')
for name,logic,refs_ in [
('not_started','Ustuvor faktlar yo‘q','oauto'),('ready','Faqat pending qoldi','oauto'),('print_preflight','Rang sinovi mavjud','oauto'),
('in_progress','roll_detached mavjud yoki queue in_progress','oauto'),('paused','Paused bor, yuqori shartlar yo‘q','oauto'),
('frozen','Global frozen. Lokal frozen umumiy proyeksiyada paused bo‘lishi mumkin','otx'),
('waiting_next_stage','waiting_next_stage_count>0, completed queue ustun kelmagan','oauto'),
('partially_completed','Kamida bitta completed queue, hali terminal emas','oauto'),
('completed','ProductionCompleted yoki Closed va issue soni 0','oauto'),
('completed_with_issue','ProductionCompleted yoki Closed va issue soni > 0','oauto')]:
    facet('order','op_'+name,'released in_progress production_completed closed cancelled','operational_status='+name,logic+'. Ustuvorlik uchun lifecycle hujjatini ko‘ring.',refs_+' otx')
facet('order','free_wip','released in_progress production_completed closed cancelled','flow_status=free_wip, free>0 va waiting_next_stage=0, operational != print_preflight','Stock status bo‘sh. Work va flow boshqa qiymat bo‘lishi mumkin.','odetail otx','oend')
facet('order','accepted','released in_progress production_completed closed cancelled','accepted>0, free=waiting_next_stage=in_use=0, operational != print_preflight','flow_status=accepted_to_stock, stock_status=accepted.','odetail otx')
cover('order.released.begin',v='onoreg olife oend')
cover('order.in_progress.finish',vx='olife orep qrepeat oend',ng='stpeer stin')
cover('order.released.finish',g='onoreg')
cover('order.production_completed.reopen',vrxh='reok',ng='rebad')
cover('order.in_progress.reopen',vrx='relam',g='reother')
cover('order.released.early_close',vrxh='early',ng='early')
cover('order.in_progress.early_close',vsxh='earlyrun earlyf earlynote')
cover('order.released.delete',ng='delhead delmat delop')
cover('order.cancelled.archive',vx='early')
