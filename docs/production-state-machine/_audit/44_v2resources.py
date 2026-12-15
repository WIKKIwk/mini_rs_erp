VWORKERS='ad:admin_users_workers_MobileApiAdminUsersWorkers_methods_'
VWORKUI=VAD+'admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01'
VAPPUI=VAD+'admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_'
vanchors('vapp',('ad:admin_items_MobileApiAdminItems_methods_01',391),('ad:admin_items_MobileApiAdminItems_methods_04',(153,175),(205,255),(274,308)),('ad:admin_items_helpers_part_01',417),(VAPPUI+'01',172),(VAPPUI+'02',9))
vanchors('vwork',(VWORKERS+'01',64,168,353,386,419),(VWORKERS+'02',(79,95),(129,153)),(VWORKUI,274,345,(410,436),(507,542)))
vanchors('vroles',(VWORKERS+'01',32),(VWORKERS+'02',(399,416)),(VWORKUI,(184,222)),(VAD+'admin_roles_screen_widgets_part_01',(153,180)))
vanchors('vgroups',(VWORKERS+'02',210,(303,321)),(VAD+'admin_worker_settings_screen_models_part_03',44,(231,266)))
vtest('vapp','admin_raw_material_rules_screen_test_cases_resplit_part_01',[140],'api')
vtest('vgrp','admin_canonical_apparatus_contract_test',[401],'api')
vtest('vrole','admin_roles_screen_test_helpers_part_01',[106,216,258])
vtest('vbrig','brigader_role_test',[53,141])
vtest('vwprofile','admin_worker_detail_screen_test',[16,127])
vtest('vbatch','admin_production_map_test_screen_test_cases_resplit_part_05',[352])
par('apparatus','GET/POST/PATCH/PUT/DELETE','!apparatus !apparatus/{id} #capacity','Apparatus settings → adminCreateApparatus, boshqa patchlar va capacity panel.','Yangi draft POST, existingga PATCH expected_revision va command key. Capacity PUT expected_revision.','Kanonik identity va artifact tekshiruvi, revision CAS, projection va outbox.','AdminApparatus yoki capacity uchun nested revision qaytadi.','Panel ma’lumoti qayta olinadi. Keyingi operatsiya joriy revisionga bog‘liq.','vapp vcap machhttp mach machdb machv caphttp','vapp140 apcreate apname apcas apret apupdate capedit','PARTIAL','Full replacement, yangi retired draft va DELETE retire ERPda. V2 faol ekrani yoki to‘liq call path topilmadi.')
par('workers','GET/POST/DELETE','!workers !workers/delete-check','Settings → create/edit. Delete check va confirmation.','Worker input yoki id va confirm_connections.','Ochiq session va checkout delete bloklari. Deactivate va aloqalarni tozalash.','Worker yoki 200. 409 → AdminWorkerDeletionRejected.check.','Blok sababini dialogda chiqaradi. Successda worker va group versiyasi yangilanib tanlov tozalanadi.','vwork workerhttp worker workerdb authstore groupdb openworker','wcreate wdelete wblock wqolip wret whist')
par('roles','GET/PUT','!role-assignments','Admin roles yoki worker card → adminUpsertRoleAssignment. Brigader uchun ERPda alohida subset.','principalRole, ref, roleId, assignedApparatus va item groups JSON.','Role subset va canonical ID normalizatsiyasi. Role store saqlanadi. Umumiy yo‘lda Rezka master active-work blokiga teng shart topilmadi.','AdminRoleAssignment yoki xato.','Roles ro‘yxati yangilanadi yoki worker scope reload. Workerning eski sessiyasi darhol yangilanishi UNKNOWN.','vroles authsvc authhttp authstore authz openworker','vrole106 vrole216 vrole258 vbrig53 vbrig141 wlogin','MATCH','Brigader identity va sahifa testlari assignmentni ijro etmaydi.')
par('rm_assign','GET/PUT','rezka-master/workers','Rezka master → worker settings. Umumiy rol yozishdan alohida.','worker_id, apparatus_ids va previous_apparatus_ids.','Eski cut to‘plami, scope va faol ish tekshiruvi. Boshqa apparatuslar saqlanadi.','Success yoki stale yoki band sabab kodi.','_load orqali yangilanadi. Stale va bloklangan uskunalar alohida xabar.','vrm vroles rmhttp authstore openworker','rmroute rmassign rmwork')
par('groups','GET/PUT','!worker-groups','Worker settings → guruh formasi → savingCodes.','WorkerGroup, ixtiyoriy previous_apparatus_id va previous_group_code.','Normalizatsiya, smena, takroriy worker va guruh delta yozuvi.','AdminWorkerGroup.','Saved bilan guruh yangilanadi, zarur bo‘lsa reload. Smena boundary mustaqil session event chiqarmaydi.','vgroups grouphttp group groupn groupdb','vgrp401 vwprofile16 vwprofile127 wgroup wrename grp grpid')
cover('apparatus.active.patch',a='vapp140')
cover('routing.pending.move_batch',u='vbatch352')
# An order alert is a request for help, not an assignment. Keep transport boundary explicit.
ref('alert','h:order_alerts','OrderAlertKind','production_map_order_alert',(81,112),(121,188),'alert_recipients')
ref('alerttg','e:src/telegram/alerts/service','enqueue_order_alert','start_alert_worker')
ref('alertjob','e:src/telegram/store_alerts','enqueue_alert','due_alert','finish_alert')
httptests('order_alerts',"""almat 78 Material bo‘yicha bir xil request ID qayta yuborilishi.
almol 113 Qolip uchun blocked yoki removed qabul qiluvchi tashlanadi.
alpartial 170 Qisman yuborish va takroriy xabarsiz retry.
alnone 206 Recipient yo‘q yoki target yaroqsiz.
altg 321 Chat va Telegram enqueue takrorlanmasligi.""")
role('alert','Aparatchi','ApparatusQueueManage va is_apparatus_operator','Principal va biriktirilgan apparat','Map node kanonik ID bilan mos','RawMaterial → MaterialTaminotchi. Qolip → Qolipchi.','alert')
ent('alert','Buyurtma bo‘yicha material yoki qolip chaqiruvi','order_id × kind × request_id, conversation ichida client_message_id. Telegramda principal va apparatus ham kalitga kiradi.','DM, push outbox va ixtiyoriy Telegram alert_jobs','Transportga topshirish bilan ta’minot tayyorligi o‘zgarmaydi. Bir nechta oluvchi bitta umumiy transaction emas.','alert alerttg alertjob','Yo‘q → qisman yoki qabul qilingan. Bir xil key bilan qayta yuborish. Tashqi delivery alohida.','map assignment supply')
sts('alert',"""none Ushbu buyruqdan saqlangan xabar yoki job dalili yo‘q.|alert|absence
partial Avvalgi qabul qiluvchiga DM yozilgan, navbatdagi qadamda xato.|alert|derived
accepted API ok. Kamida bitta chat recipient yoki telegram_queued=true, buyruq qabul qilingan.|alert alerttg|derived""")
guard('alert','request_id 1..80 ASCII alnum yoki tire. Order va mos assignment, operator, apparatus node. Kamida bitta oluvchi yoki Telegram enqueue.','alert alerttg','400/403/404 yoki send_failed. Qisman DM qolishi mumkin.','alnone almol alpartial')
action('alert','send','none,partial>accepted','order-alert','alert','Qabul qiluvchi bor, yuborish tarmog‘i tugadi.','alert','alert alerttg alertjob','Har bir DM alohida, optional Telegram job dedupe.','assignment supply map',add='DM va push outbox yoki alert_job',hist='client_message_id, request_id, recipient',side='Qabul qilindi, yetkazilgani isbotlanmaydi.',flow='alert',other='-')
action('alert','interrupt','none,partial>partial','Oraliq delivery xatosi','alert','Avvalgi oluvchiga yozilgach boshqa oluvchi yoki Telegramda xato.','alert','alert alerttg','Yozilgan DMlar qoladi.','supply',add='Birinchi recipient DM',side='UI xatoni ko‘rsatadi.',back='Shu request_id bilan retry.',flow='alert',other='-')
action('alert','retry','accepted>=','Bir xil requestni takrorlash','alert','Ayni actor, apparatus, oluvchilar, order, tur va request ID.','alert','alert alertjob','Har chat va job oldingi kalitni taniydi.','supply',hist='Oldingi xabar saqlanadi.',flow='alert',other='-',replay='Oluvchi tarkibi almashsa yangi suhbatga yuborilishi mumkin.')
facet('alert','tg_queued','accepted','Telegram job.delivered=false va last_error yo‘q.','Job due bo‘lsa worker alohida yuboradi.','alerttg alertjob','altg')
facet('alert','tg_retry','accepted','!delivered va last_error bor.','attempts ortadi, next_attempt_at bilan kechikadi.','alerttg alertjob')
facet('alert','tg_sent','accepted','Job.delivered=true.','Due selector bu IDni olmaydi. Telegramdagi o‘qish dalili emas.','alertjob')
cover('alert.none.send',vx='almat almol altg',ng='alnone')
cover('alert.none.interrupt alert.partial.send',vsh='alpartial')
cover('alert.accepted.retry',vdh='almat altg')
pair('alpartial','alert.none.interrupt alert.partial.send')
pair('almat','alert.none.send alert.accepted.retry')
scenario('alert','Chaqiruv → qisman yuborish → qayta urinish','alert.none.interrupt alert.partial.send','Avvalgi qabul qiluvchilarni takrorlamasdan ikkinchisiga yetishi mumkin.','Chat kaliti saqlanadi.','Assignment alohida qaror.','alert alertjob','alpartial',boundary=True)
link('alert','supply','Yordam so‘rash','Chat yoki Telegramda xabar borligi assignment yoki readiness yaratmaydi.','alert sup','almat altg')
vanchors('valert',('ad:order_alert',(14,45)),('f:aparatchi/presentation/widgets/order_alert_button',(28,74)))
vtest('valert','order_alert_button_test',[57])
vpart('vaalert','order_alert',[96,118])
par('alert','POST','#order-alert','Aparatchi detail → xomashyo yoki qolip bo‘yicha tugma. Start bloklangan bo‘lishi mumkin.','order_id, apparatus, kind va request_id.','Actor, assignment, node, oluvchilar, chat va Telegram navbati.','ok, recipient_count va telegram_queued.','Joriy ID bo‘lsa sent. Xatoda ID saqlanadi va retry mumkin.','valert alert alerttg alertjob','valert57 vaalert96 vaalert118 alpartial alnone altg','MATCH','V2 tugma shartidan serverda albatta resurs yetishmovchiligi tekshiriladi degan xulosa chiqmaydi.')
cover('alert.none.send',u='valert57 vaalert96 vaalert118')
