ref('frget','h:rezka_output_report','production_map_rezka_output_report',(44,110),'report_error')
ref('frread','q:rezka_output_report','current_rezka_output_report',(40,78),(130,180))
vanchors('vfrread',('ad:admin_rezka_output_report',(30,46),(56,79)),('or:detail/read_only_sheet',(3429,3476)))
vtest('vfrget','rezka_output_report_read_api_test',[56,79,100,127,139,169,182],'api')
vtest('vfrsave','rezka_output_report_api_test',[33,74,123,159,184,215],'api')
par('frget','GET','#rezka-output-report','Karta sheet → reloadRezkaOutputReport, session scope va frame layout.','apparatus, order_id. Trainingga yuborilmaydi.','Kanonik uskuna, active session, order va hisob sikli. Scope qayta tekshiriladi. Shared revision siljisa faqat shu hisobot qayta solishtiriladi. Doimiy yozuv yo‘q.','report, kadr_counts, atomic_frame_save, peremotka_supported, status, epoch, rev. O‘zgargan sikl conflict.','Kadrlar va sikl tekshiriladi. Faqat bo‘sh bodyli 404 eski control readerni yoqadi. Boshqa xatolarda read rad.','frget frread frwrite vfrread','frref frclose vfrget56 vfrget79 vfrget100 vfrget127 vfrget139 vfrget169 vfrget182 vfrsave123 vfrsave215')
for a in ('measure','issue','rewind','repeat','correct','close'):
    events['EVENT-FRAME-'+uid(a)]['flow'].append('FLOW-FRGET')
cover('frame.pending.measure',a='vfrsave33 vfrsave184')
cover('frame.pending.issue',a='vfrsave74')
cover('frame.measured.close',a='vfrsave159')

ref('lw','h:completion','production_map_live',(32,104),'require_any_live_capability','production_map_live_socket')
ref('lview','h:live_delta','read_view_consistent','snapshot_patch_for_protocol','view_patch')
ref('ldeliver','h:live_delta_parts/delivery','delivery','send_delivery','production_map_state_live_socket')
ref('lhistory','h:live_feed','recover','prune')
ref('lscope','h:live_hub','feed_for_protocol','snapshot_patch_for_protocol')
ref('lget','a:admin/production_maps_parts/part_02',(33,90),(123,168),(361,404))
ref('lservice','c:service_parts/resolve_canonical_apparatus','queue_events_replay','live_snapshot_shared_with_revision')
ref('lpg','b:postgres_production_map_parts/maps',(146,173))
group('h:live_feed',"""lchain 162 Exact cursor va to‘liq zanjir.
lskip 179 Bo‘sh qadamni tashlab ketish.
lcompact 191 Protokol identifikatori.
levict 203 Tarixdan chiqarilgan cursor resync talab qiladi.
lexpire 217 Vaqt va kattalik chegarasi.""")
group('h:live_hub',"""lactor 247 Ikki aktor private feedi alohida.
lwire 257 Wire versiyalari replay tarixini bo‘lishmaydi.
lwindow 291 Projection faqat bir xil ruxsatli oynada umumiy.
lbuild 310 Bir xil kontekstda bitta projection.
lhold 339 Inactive limit active feedga ta’sir qilmaydi.
lprivate 350 Shared patchda shaxsiy maydonlar yo‘q.""")
group('h:live_delta_tests',"""lscope 19 Assignment qaytarilganda ham boshqa scope replay bo‘lmaydi.
lnoop 116 Foydasiz o‘zgarishdan keyingi material delta.
lbeat 153 Heartbeat va bo‘sh o‘zgarish.
lgap 175 Scope o‘zgarishi va katta delta resync qiladi.
lpre 210 Rang sinovida shared uskuna va stage bog‘lanishi.
lroute 244 Ko‘rinmas order route bog‘liqligi saqlanadi.
lclr 275 Faqat o‘zgargan rang.
lclrh 361 Kechikkan historydan foydalanilmaydi.
lunch 369 O‘zgarmagan field yuborilmaydi.
lremove 375 Order upsert va removal.
ldel 401 Deleted apparatus.
lempty 413 Bo‘sh scope saqlanadi.""")
group('c:tests/service_flow','lprojection 797 Live state saqlangan operatsion proyeksiyadan olinadi.')
vanchors('vlwire',('ad:admin_production_map_MobileApiAdminProductionMap_methods_02',(423,460),(635,663)),('ad:admin_queue_state_models_part_02',(10,39),(97,119)))
vanchors('vlcache',('or:sync/snapshot_cache',(73,88),(101,116),(212,253),(272,300)),('or:sync/live_state',(107,128),(163,181),(441,466),(517,538)))
vanchors('vlpatch',('or:sync/live_state',(592,639),(650,679),(741,796),(891,946)))
vanchors('vldetail',('wo:queue_list',(98,126)),('wo:temporary_pause',(34,42)),('wo:cancel_start',(4,16)),('wo:re_pause',(4,18)),('wo:reactivation_reclose',(30,37)))
vtest('vlc','production_persistent_worker_cache_test',[281,331,350,390,421,434,452,560,612,638])
vtest('vlp','admin_production_map_live_delta_test',[40],'api')
vpart('vlss','sequence_stream_sync',[140,170,293])
vpart('vldp','persistent_page_cache',[100])
par('queue_live','GET/WS','#sequence #live','Worker va admin → _startWorkerLive yoki _startAdminLive, oynaga mos cache va canonical snapshot.','worker_scope, projection, queue_limit/search, epoch, rev, scope. state_delta_v1/v2 yoki paged protokol.','Ruxsatli oynani va tegishli assignmentni qayta tekshiradi. Umumiy snapshot revision va shaxsiy patchlar, RAMda cheklangan replay. O‘qish production holatini o‘zgartirmaydi.','Snapshot yoki delta va state_ready, uzilgan tarixda resync.','_applyCanonicalStateDelta bazaga moslashtiradi. Epoch, revision, scope yoki pending action nomos bo‘lsa qayta o‘qish. Warm listda alohida detail ayrim amallarga yetarli.','vlwire vlcache vlpatch vldetail lw lget lservice lview ldeliver lhistory lscope','lprojection lactor lwire lwindow lbuild lhold lprivate lscope lnoop lbeat lgap lpre lroute lclr lclrh lunch lremove ldel lempty lchain lskip lcompact levict lexpire vlc281 vlc331 vlc350 vlc390 vlc421 vlc434 vlc452 vlc560 vlc612 vlc638 vlss140 vlss170 vlss293 vldp100')
par('seq_replay','GET','#replay','Navbat joylashuvi versiyalari orasida uzilish → _sequenceReplayInFlight.','apparatus, from_rev, to_rev. Farq 200 dan kichik.','0 ≤ from_rev ≤ to_rev va canonical ID. mini_queue_events revision bo‘yicha ASC, LIMIT 200. Session command replay emas.','events va epoch.','Har bir delta uchun apparat, epoch, baza va ops tekshiriladi. To‘liq bo‘lsa sequence commit, finally reconcile. Umumiy snapshot revision bu bilan o‘zgarmaydi.','vlwire vlpatch lget lservice lpg','vlp40 vlss140 vlss170 vlss293')
events['EVENT-SEQUENCE-MOVE']['flow'].append('FLOW-SEQ-REPLAY')
role('queue_view','Apparat navbatini o‘quvchi V2 foydalanuvchisi','require_any_live_capability yoki paged guard va snapshot scope. Rezka master worker scope.','Hisob, generation va assignment scope bir xil bo‘lishi kerak.','Canonical apparatus va tanlangan oyna.','Session va material action control alohida tekshiriladi.','lw lview lget vlwire vlcache vldetail')
ent('queue_view','V2 navbat nusxasining ishonchliligi','account × worker scope × window × epoch × rev','V2 canonical snapshot, _canonicalCacheAwaitingValidation, _queueSnapshotNeedsReconcile. ERP jonli feed tarixi va mini_queue_events.','Bitta ochiq orders oynasidagi ma’lumotning yangiligi. Asosiy navbat holati alohida.','vlwire vlcache vlpatch lview lhistory lpg','Cache bo‘lsa ko‘rsatish → server tasdig‘i. Gap yoki scope drift → yangilash. Eski eventlar tashlanadi.','queue sequence session assignment frame')
sts('queue_view',"""empty _canonicalQueueSnapshot yo‘q.|vlcache|absence
cached Snapshot bor va _canonicalCacheAwaitingValidation=true. Boshqa bayroqlardan ustun.|vlcache|derived
ready Snapshot bor, cache tasdiq kutmaydi va _queueSnapshotNeedsReconcile=false. Har bir write uchun qo‘shimcha guardlar saqlanadi.|vlcache vlpatch|derived
dirty Snapshot bor, cache tasdiq kutmaydi, _queueSnapshotNeedsReconcile=true.|vlpatch vldetail|derived""")
facet('queue_view','detail','cached','Aynan shu order va control, account, window generation, queue generation, epoch mos va revision kam emas.','Yangi detail bilan Temporary Pause va Cancel Start guardi umumiy reconcile shartidan o‘ta oladi. Re-pause va Reclose uchun shunday istisno ko‘rinmadi.','vldetail')
facet('queue_view','pending','ready dirty cached','_pendingQueueActionRevision != null','Tegishli action epoch va rev yetib kelmagan bo‘lsa tayyorlikni qabul qilish yoki warm snapshot saqlash cheklanishi mumkin.','vlcache vlpatch')
guard('qcache','Valid schema, current owner, account, generation, cursor va worker scope. Mavjud kechroq snapshot o‘rniga cache yozilmaydi.','vlcache','Cache qo‘llanmaydi.','vlc281 vlc421 vlc434 vlc638')
guard('qready','Epoch, rev va scope ayni nusxaga mos. resync=false. Reconcile kerak bo‘lsa recovered, sequence gap yo‘q va pending yozuv cursor yetarli.','vlcache ldeliver lscope','Resync yoki qayta o‘qish.','lchain lscope lgap vlc331 vlc390')
guard('qpatch','Baza scope, epoch va revision teng, o‘zgargan tartibdan orqada emas. Retired yoki aniq eski delta e’tiborsiz qoldiriladi.','vlpatch lview lhistory','Mos bo‘lmagan yangi delta → reconcile.','lchain lskip lwire vlc350')
guard('qrest','Snapshot generation va revision yangi yoki teng, epoch retired emas. Scope va order sequence joriy.','vlpatch lget lview','Kechikkan response qo‘llanmaydi.','vlc390 vlc560')
for a,m,title,g,side in [
 ('restore','empty>cached','Disk yoki warm snapshot','qcache','Mahalliy qatorlar ko‘rinadi, hali butun navbat uchun authority yo‘q.'),
 ('confirm','cached,dirty,ready>ready','state_ready mos','qready','Reconcile va validation flaglari tozalanadi.'),
 ('fetch','*>ready','REST yoki WSdan canonical snapshot qo‘llash','qrest','Yangilangan map, orders va cursor.'),
 ('patch','cached>= ready,dirty>ready','Mos state delta qo‘llash','qpatch','Cursor yoki qatorlar, extras va pending decisionlar yangilanadi. Cached nusxa ready kelguncha sertifikatlanmaydi.'),
 ('mismatch','ready,dirty>dirty cached>=','Yangi delta scope yoki bazaga mos emas','','Kanonik HTTP yangilanish so‘raladi. Cache flagi saqlanadi.'),
 ('delayed','cached,ready,dirty>=','Eski epoch yoki avval qoplangan delta','','Hech qaysi yangi qator orqaga qaytmaydi.'),
 ('replay','ready,dirty,cached>=','Sequence replay javobini qo‘llash','','Faqat sequence version va IDs. Keyin snapshot so‘rovi.')]:
    action('queue_view',a,m,title,'queue_view','Joriy oyna mounted. '+('app ID va epoch mos, tartib ops zanjiri to‘liq, yakuniy revision=toRev.' if a=='replay' else title),g or ('qpatch' if a=='replay' else ''),'vlcache vlpatch vlwire vldetail lget lw lview ldeliver lhistory lpg','Ishlab chiqarish jadvallariga yozmaydi.','queue sequence session assignment',upd='V2 xotiradagi ko‘rinish va tegishli belgilar.' if a!='delayed' else '',side=side,flow='seq_replay' if a=='replay' else 'queue_live',other='-' if a!='restore' else 'D',deny='Restore mavjud canonical nusxani bosmaydi.')
cover('queue_view.empty.restore',u='vlc331 vlc350 vlc390 vlc452 vlc612')
cover('queue_view.cached.confirm queue_view.cached.patch',u='vlc350')
cover('queue_view.cached.fetch',u='vlc390')
cover('queue_view.empty.fetch',u='vlc421')
link('assignment','queue_view','Worker scope o‘zgaradi','Shu revisionda ham eski doiradagi private replay qayta ishlatilmaydi.','lview ldeliver vlcache lscope','lscope lactor vlc434')
link('sequence','queue_view','Reorder → replay','Lokal sequence revision va global snapshot revision alohida yuradi.','lpg lget vlpatch','vlp40 vlss140 vlss170 vlss293')
link('queue_view','session','Cached list va yangi scoped detail','Temporary Pause va Cancel Start uchun detail aniq orderdan bo‘lsa tekshirilishi mumkin. Boshqa guardlar shart.','vldetail vlcache','vlc612')
inv('scope','Boshqa scope yoki eski revisiondan kelgan delta joriy navbatni tasdiqlamaydi.','queue_view sequence assignment','queue_view.*.confirm queue_view.*.patch queue_view.*.delayed queue_view.*.fetch','Live view assignment re-read, delivery replay va V2 generation/epoch/revision.','Qurilma qayta ulanishida oldingi accountning kech qolgan detaili.','lview ldeliver vlpatch vlcache vldetail','lscope lactor lgap vlc390 vlc434 vlc560 vlc638','Bir xil revision va boshqa assignmentda delayed detail hamda kech qolgan websocketni birga yuborish.')
spec('warm','Cache ko‘rinib turibdi. A uchun yangi scoped detail, B uchun eski detail.','Temporary Pause, Cancel Start, Re-pause va Reclose guardlarini tekshirish. So‘ng window generationni almashtirish.','Barcha boshqa shartlar bajarilganda faqat A detaili birinchi ikkita amal uchun reconcile istisnosiga kiradi. Re-pause va Reclose kutadi. Scope o‘zgarsa eski A ham o‘tmaydi.','queue_view.empty.restore queue_view.cached.confirm session.active.temporary session.active.cancel_start session.active.re_pause session.active.reclose','vldetail vlcache vlpatch')
scenario('warm','Kesh → delta → state_ready','queue_view.empty.restore queue_view.cached.patch queue_view.cached.confirm','Diskdagi qatorlar tarmoqdan oldin ko‘rinadi. Delta mos tushsa yangilanadi. Faqat mos ready yoki snapshot butun ro‘yxatni tasdiqlaydi.','Cache owner saqlanadi. Eski account keyingi oynaga kirmasligi kerak.','Detail va order control guardlari davom etadi.','vlcache vlpatch ldeliver','vlc350','V2 fixture. Jonli server bilan reconnect bajarilmadi.',False,True,'vlc390 vlc452 lchain')
