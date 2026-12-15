ref('machddl','g:69',65,122,180)
ref('machtype','e:crates/mini_rs_apparatus_contract/src/isa95/model','LifecycleState')
ref('machv','e:crates/mini_rs_apparatus_contract/src/isa95/validation',(250,263))
ref('mach','l:apparatus_standard/service/repository','materialize_revision','apply_patch')
ref('machdb','b:postgres_canonical_apparatus/mutations','commit','insert_identity','insert_revision','cas_head','insert_outbox')
ref('machhttp','a:admin/system/apparatus','apparatus','apparatus_detail')
ref('machlive','c:service_parts/resolve_canonical_apparatus','resolve_canonical_apparatus','active_canonical_apparatuses','snapshot_canonical_apparatuses')
ref('worker','l:workers',(87,143))
ref('workerdb','b:postgres_worker','workers','workers_by_ids','upsert_worker','deactivate_worker','sync_phone_alias')
ref('workerhttp','a:admin/workers','workers','worker_delete_check','worker_deletion_check',(150,176),(334,347))
ref('openworker','p:order_query/helpers','load_active_order_run_sessions_for_worker',(362,385))
ref('authz','l:authz/normalize','normalize_role_assignment','normalize_assigned_apparatus')
ref('authsvc','l:admin/service/roles','principal_is_active','upsert_role_assignment','delete_role_assignment','principal_assigned_apparatus','principal_assignment')
ref('authhttp','a:admin/system/roles','role_assignments',(87,131))
ref('rmhttp','a:admin/rezka_master','authorize_master','active_cut_ids','workers','assign_worker',(250,308))
ref('authcfg','e:src/app_parts/build_admin_service','build_admin_service')
ref('authstore','e:src/store/role_store','put_role_assignment','delete_role_assignment','canonicalize_assignment')
ref('group','l:worker_groups','WorkerGroupRecord',(135,162),'apply_worker_group_mutation')
ref('groupn','l:worker_groups/normalize','normalize_input','normalize_shift','normalize_time','normalize_work_days','ensure_workers_not_duplicated')
ref('groupdb','b:postgres_worker_group','upsert_group','remove_worker_from_groups','ensure_workers_active','persist_group_delta','save_group')
ref('grouphttp','a:admin/workers_profiles','worker_groups')
ref('people','c:participants','stage_participants','project_participants','state_rank')
ref('peoplehttp','h:participants',1)
group('b:postgres_canonical_apparatus/tests/repository',"""apcreate 144 Canonical artifact va projection mosligi.
apname 251 Ism o‘zgarsa ID saqlanadi.
apcas 303 Parallel revision.
apret 364 Retired immutable va physical asset unique.
apupdate 411 Full update va AASX replacement bittadan revision.""",'postgres')
group('e:src/http/admin_route_tests/workers',"""wcreate 12 Ishchi alohida directory va level.
wdelete 161 Confirmation va tozalash.
wblock 269 Active ish bo‘lsa confirmation bilan ham rad.
wqolip 334 Open checkout deletionni to‘sadi.
wgroup 420 Guruh, jadval va worker exclusivity.
wrename 632 Eski guruh qoldirmasdan rename.
wlogin 685 Login javobida assigned.
whist 944 Ismdosh yangi worker oldingi tarixni olmaydi.""",'http')
group('e:src/http/admin_route_tests/rezka_master',"""rmroute 90 Rezka master faqat mos apparatlar.
rmassign 171 Faqat cut qismi va stale selection.
rmwork 364 Faqat o‘z active ishiga ega olib tashlanayotgan apparat blok, paused/frozen/detached olib tashlanadi.
rmflags 477 Cut scope ichida flaglar va paddon.""",'http')
group('l:worker_groups/tests',"""grp 17 Smena jadvali va duplicate worker.
grprename 137 Rename eski qatorni qoldirmaydi.
grpid 180 Teng nomlarda ham alohida ID.
grptitle 219 Title canonical ID o‘rnini bosmaydi.
grppar 232 Parallel turli guruhlar saqlanadi.""",'memory')
tst('wret','l:workers',403,'Deactivated worker saqlanadi, active ro‘yxatda yo‘q.','memory')
tst('appscope','l:authz_tests',86,'Title ruxsat bermaydi. Aniq canonical ID.')
tst('peoplet','c:participants',217,'Starter, handed off va current farqi, admin approval worker bo‘lmaydi.')
tst('peoplelegacy','c:participants',252,'Stage noaniq legacy runlar chiqarib tashlanadi.')
role('catalog','Uskuna sozlovchi','authorize_apparatus va ProductionMapManage','Command actor principal, command_id','Canonical ID, physical_asset_id va expected_revision','Runtime profile va material siyosati ta’sirlanadi.','machhttp machdb caphttp')
ent('apparatus','Kanonik apparat konfiguratsiyasi','immutable apparatus_id va physical_asset_id','mini_canonical_apparatus_identities, revisions, heads, change_outbox, runtime projections','Uskuna katalogining active bo‘lishi productionda band degani emas. Nom identifikator emas.','machddl machtype machdb machlive','Yangi revision yoki patch → yangilangan runtime. Retired bo‘lgach ayni identity o‘zgarmaydi.','machine queue schedule assignment routing')
sts('apparatus',"""absent Canonical head yo‘q.|machdb|absence
active lifecycle.state=active, retirement_reason yo‘q.
retired lifecycle.state=retired, valid reason bor. Ayni identity o‘zgarmaydi.|machv mach|stored|IMPLEMENTED|terminal""",'machtype machv')
guard('apparatus','AASX round trip va draft valid. Update uchun current active, identity immutable, expected_revision mos. Yangi identity unique.','mach machdb machv','RevisionConflict / Retired / IdentityConflict','apcas apret apcreate')
guard('live_apparatus','Kanonik ID teng, manba coherent va revision active. Snapshot ayrim nosog‘lom konfiguratsiyani chetlab o‘tishi mumkin.','machlive','StoreFailed','appscope')
for a,m,label in [('create','absent>active','POST active draft'),('create_retired','absent>retired','POST retired draft va sabab'),('patch','active>=','PATCH, capacity yoki boshqa profil'),('update','active>=','PUT active draft'),('retire','active>retired','DELETE retire yoki PUT orqali retired draft')]:
    action('apparatus',a,m,label,'catalog','Yaroqli revision va lifecycle. DELETE uchun sabab.','apparatus','mach machv machhttp machdb machlive caphttp','Yangi revision, head va projection bitta transactionda.','machine routing schedule assignment',add='Birinchi marta identity. Revision, AASX artifact va change outbox.',upd='Head va derived projectionlar',hist='Actor, vaqt, command_id, source va tarixiy revision',side='Cache va live yangilanadi. Retired keyingi resolve da faol topilmaydi.',flow='apparatus',other='D',deny='Create boshqa identity oladi. Update va retire joriy active head kutadi.',back='Active bo‘lsa yangi revision. Retiredga restore topilmadi.')
cover('apparatus.absent.create',vx='apcreate apret')
cover('apparatus.active.update',vsh='apname apupdate',ng='apcas')
cover('apparatus.active.patch',vx='capedit')
cover('apparatus.active.retire',vs='apret')
cover('apparatus.retired.update',n='apret')
link('apparatus','machine','Retire','Faol ro‘yxatdan chiqaradi. Allaqachon ochilgan runni yakunlash komandasi bu writerda topilmadi.','machdb machlive qexec','apret')
finding('retire_run','P1','Faol apparatni retire qilish bilan ochiq run orasidagi xavf','Active yoki paused ish bilan lifecycle retired yozish va keyin Resume / Finish.','Revision commit active headni tekshiradi. Session bandligini tekshirish ko‘rinmadi. Navbatdagi resolve active bo‘lishni kutadi. Retired revision o‘zgarmaydi.','Ochiq ish borida retire siyosati UNKNOWN.','Tashqi guard bo‘lmasa sessionga odatiy yo‘ldan qaytib bo‘lmasligi mumkin.','mach machdb machhttp machlive qexec','apret','UNKNOWN')
spec('retire_run','Active, paused, preflight va bo‘sh apparatli to‘rtta fixture.','Retire va keyingi queue-action yoki transfer.','Retire rad etilsa oldingi revision qolishi, aks holda qonuniy chiqish va QR ownership aniqlanishi kerak. Yetim ish bo‘lmasin.','apparatus.active.retire queue.paused.resume queue.in_progress.complete','machdb machlive qexec')
question('retire','Ochiq run, sinov yoki rezerv bilan apparatni retire qilish bloklanadimi?','Yakunlash uchun kanonik apparat active bo‘lishi shart.','machlive machdb qexec')

role('staff','Admin workspace va ruxsat doirasidagi brigader','AdminAccess va worker identity target cheklovi','Worker ID. Telefon alias va ism ID o‘rnini bosmaydi.','Guruh uchun canonical ID','Ochiq qolip checkout yoki ishlab chiqarish ishi o‘chirishga to‘siq.','workerhttp grouphttp openworker')
role('role_edit','Role menejeri yoki brigader','RoleCapabilityManage. Brigader tarmog‘ida RoleCapabilityRead yoki Manage va ruxsatli staff role subset, admin target rad.','principal_role × principal_ref','Canonical IDlar, bo‘sh ro‘yxat mumkin.','assigned_item_groups alohida.','authhttp authsvc authz')
role('rm_assign','Rezka master','RezkaMasterAccess, principal.role=RezkaMaster va route scope','Mavjud cut assignmentli faol ishchi.','Faqat active cut IDlar, boshqalari saqlanadi.','Item groups saqlanadi.','rmhttp scope_rm scope')
ent('worker','Ishchi faol identifikatori','mini_workers.id','active, deactivated_at, preparation_only, mini_worker_identity_aliases.valid_from/valid_to','Ishlab chiqarish kirishiga ta’sir etuvchi faollik. Bir xil ism shared history emas. Tayyorlov-only ishchilari maxsus endpointda.','workerdb worker workerhttp','Upsert active. Tahrir, ish va guruh. Delete active=false qiladi. Xuddi shu ID keyingi POSTda non-preparation recordni yana faollashtirishi mumkin.','assignment shift session team mold')
sts('worker',"""absent ID yo‘q.|workerdb|absence
active active=true, oddiy worker directory uchun preparation_only=false.
inactive active=false va deactivated_at mavjud. History identifikatori saqlanadi.""",'workerdb')
facet('worker','prep','active inactive','preparation_only=true','Generic list va update foydalana olmaydi. workers_by_ids active tekshiradi. Maxsus credential va jamoa orqali.','workerdb')
guard('worker','Bo‘sh bo‘lmagan ism va yaroqli level, phone uniqueness. POSTda ID bo‘sh bo‘lsa yangi ID. Oddiy yo‘l preparation_only ni almashtirmaydi.','worker workerdb workerhttp','MissingName / invalid level / duplicate phone / not found','wcreate')
guard('worker_delete','Active, paused, frozen, roll_detached ichida requeued_at_tail bo‘lmagan run va ochiq qolip checkout yo‘q. Group, role, item yoki apparatus bog‘lanishida confirm_connections.','workerhttp openworker workerdb','409 blocked yoki requires_confirmation','wblock wqolip wdelete')
action('worker','save','absent,active,inactive>active','workers POST','staff','Non-preparation worker.','worker','workerhttp worker workerdb','Create yoki ON CONFLICT active=true, deactivated_at=NULL.','assignment',add='Worker va zarur phone alias',upd='Ism, telefon, level, active',hist='Oldingi identity yo‘qolmaydi. Alias valid_to yangilanadi.',flow='workers',back='Guard bilan deactivation. Oldingi assignment qayta tiklanmaydi.')
action('worker','deactivate','active>inactive','DELETE workers','staff','Delete-check va zarur confirmation.','worker_delete','workerhttp workerdb groupdb authstore openworker','Aparatchi login sessiyasi bekor qilinadi. Group va rol olib tashlanadi. Worker SQL transactionda inactive.','assignment shift team session mold',upd='Worker, team membership ended_at, alias.valid_to',delete='Session auth, role assignment va group aloqasi',hist='Production run va alias oralig‘i saqlanadi.',side='Bosqichlar birgalikdagi yagona transaction emas.',flow='workers',other='D',deny='Faol worker topilishi kerak.',reverse=True,back='POST reactivation membership va rolni qayta yaratmaydi.')
cover('worker.absent.save',v='wcreate')
cover('worker.active.deactivate',vrxh='wret wdelete',ng='wblock wqolip',b='whist')
pair('wret','worker.absent.save worker.active.deactivate')
ent('assignment','Operatorning apparatga kirish biriktirmasi','principal_role × principal_ref, tanlangan apparat ID','RoleDefinitionStore JSON assignments.assigned_apparatus. Rezka master samarali scope AppState orqali.','Role biriktirmasi va run.worker_ref boshqa-boshqa ma’lumotlar. Aparatchida aniq role bo‘lmasa eski Customer kaliti fallback.','authcfg authstore authsvc scope rmhttp','Mavjud emas yoki bo‘sh → grant → qisman/to‘liq almashtirish yoki olib tashlash. Har queue amaliga yangi scope kerak.','worker machine session shift')
sts('assignment',"""none Mazkur canonical ID samarali ro‘yxatda yo‘q. Role bo‘sh yoki yo‘q bo‘lishi mumkin.|authsvc authstore|derived
assigned ID bevosita yoki legacy fallback orqali ro‘yxatda.|authsvc authstore|derived
master RezkaMaster uchun active kesish stansiyasi. Oddiy role ro‘yxatidan mustaqil.|scope|derived""")
facet('assignment','legacy','assigned','Aparatchi kaliti yo‘q va Customer ref kaliti bor','Fallback scope. Native kalit ustuvor. Ikkalasini birga o‘chirish kafolatlanmagan.','authsvc rmhttp')
guard('assignment','Role ID va ref, system base mos, canonical apparatus IDlar trim, dedupe. Admin tahriri queue mutation guard oladi, ochiq runlarni izlash bu yo‘lda topilmadi.','authz authhttp authstore authsvc','InvalidInput / forbidden','appscope wlogin')
guard('assignment_cut','Avval kamida bitta active cut bor. Avvalgi cut to‘plami mos, yangi to‘plam bo‘sh emas va faqat active cut. Aynan olib tashlanayotgan apparatda shu workerdagi active run bo‘lmasin. Paused/frozen/detached qarshilik qilmaydi.','rmhttp openworker','rezka_assignment_changed / rezka_worker_has_open_run / rezka_apparatus_required','rmassign rmwork')
for a,m,label,scope_,g in [('assign','none,assigned>assigned','role-assignments PUT, ID bor','role_edit','assignment'),('revoke','assigned>none','role-assignments PUT, ID olib tashlandi','role_edit','assignment'),('cut_add','none,assigned>assigned','Rezka master tanlaydi','rm_assign','assignment_cut'),('cut_remove','assigned>none','Rezka master IDni olib tashlaydi','rm_assign','assignment_cut'),('remove','assigned>none','Worker deactivate paytida role delete','staff','worker_delete')]:
    action('assignment',a,m,label,scope_,'Tanlangan ID bo‘yicha. remove uchun fallback scope qolmaydi deb olingan. cut_add yangi workerga birinchi cutni bermaydi.',g,'authcfg authhttp authsvc authstore rmhttp openworker workerhttp','JSON store yangi assignment ro‘yxatini yozadi yoki native kalitni o‘chiradi.','worker session machine',upd='Role va effective scope',delete='Aparatchi assignment' if a=='remove' else '',hist='Run va avvalgi hodisalar tahrirlanmaydi. JSON store tarixiy versiya bermaydi.',side='Keyingi apparat so‘rovi yangi scope bilan. Role PUT va RM o‘zgarishida live invalidate.',flow='rm_assign' if a.startswith('cut_') else 'workers' if a=='remove' else 'roles',other='-',reverse=a in ['remove','revoke','cut_remove'],back='Yangi grant orqali. Oldingi session muallifi avtomatik almashmaydi.')
action('assignment','resolve','master>=','AppState rezka scope','derived','Rezka master va faol cut.','live_apparatus','scope rmhttp scope_rm','Read-only.','apparatus',side='Faol rezka IDlar yoki xatoda bo‘sh.',flow='queue',other='-',back='Har chaqiruvda qayta hisob.')
cover('assignment.none.assign',vg='wlogin appscope')
cover('assignment.none.cut_add assignment.assigned.cut_remove',vsx='rmassign',ng='rmassign rmwork')
cover('assignment.assigned.cut_remove',vrx='rmwork')
cover('assignment.assigned.remove',vrx='wdelete',ng='wblock')
cover('assignment.master.resolve',v='rmroute')
finding('role_release','P1','Faol ishchi scope olib tashlanishining ikki yo‘li farq qiladi','Bitta aparatchining Cut-A da faol sessiyasi va Cut-B ga ruxsati bor. Alohida fixturelarda Cut-A ni olib tashlash.','Rezka master endpointi aynan shu active run uchun conflict. Umumiy role PUT IDlar va rolni tekshiradi, o‘sha session guardi yo‘q.','Ikki scope vakolatlari ataylab farqli bo‘lishi mumkin. Umumiy admin override talabi UNKNOWN.','Active run eski egada qolishi, keyingi amal uchun esa scope yo‘qligi mumkin. Bu haqiqiy endpoint farqi. Zarar productionda tasdiqlanmagan.','authhttp authsvc authstore rmhttp openworker qpermit','rmassign rmwork wblock')

ent('shift','Ishchi guruhi va smena jadvali','apparatus_id × group_code','mini_worker_groups, shift, start_time, end_time, work_days_per_week, start_day, accounting_enabled va worker_ids','Smena nomi erkin matn. Hozirgi worker assignment yoki session egasi uchun authority emas. Laminatsiyaning astatka shift reporti alohida yozuv.','group groupdb grouphttp groupn','PUT bilan guruh yoziladi yoki yangi identifikatorga ko‘chadi. Xodimni chiqarish guruhni avtomatik yopmaydi. Mustaqil shift Start va Finish writeri topilmadi.','assignment worker session')
sts('shift',"""absent Ushbu ID yo‘q.|groupdb|absence
configured Jadval saqlangan, accounting_enabled=false.
accounting Jadval saqlangan, accounting_enabled=true.""",'group groupdb')
facet('shift','no_members','configured accounting','worker_ids bo‘sh','Guruh saqlanib, biriktirilgan ishchi bo‘lmasligi mumkin.','groupn groupdb')
guard('shift','Canonical ID, group_code, shift≤64 bayt, bo‘sh bo‘lsa kunduz. Vaqt HH:MM, default 08:00 va 20:00. Kun 1..7, 0 da default. Xodim faol va boshqa guruhda emas, rename manbasi mavjud va target band emas.','group groupn groupdb grouphttp','DuplicateWorker / DuplicateGroup / GroupNotFound / InvalidSchedule','grp grprename grpid grptitle grppar')
for a,t in [('set','configured'),('enable','accounting')]:
    action('shift',a,'*>'+t,'worker-groups PUT, accounting_enabled='+str(a=='enable').lower(),'staff','Yangi yoki mavjud identifikator. Avvalgi juftlik berilsa rename.','shift','group groupn groupdb grouphttp','Group delta, vaqt va a’zolar transactionda.','worker assignment session',add='Yangi bo‘lsa mini_worker_groups',upd='Shu guruh tarkibi va shift',delete='Rename bo‘lsa avvalgi key',hist='Ish sessiyasi, eski batch va journal tahrirlanmaydi.',side='Keyingi group fetch yangilanadi. Assignment alohida.',flow='groups',back='Yangi valid PUT bilan avvalgi jadvalni kiritish mumkin.')
action('shift','remove','configured,accounting>=','Worker removal','staff','Shu worker guruh a’zosi bo‘lgan.','worker_delete','groupdb workerdb workerhttp','worker_id chiqariladi.','worker',upd='Group members',flow='workers',other='-',reverse=True,back='Faol ishchini PUT orqali qayta kiritish mumkin.')
cover('shift.absent.enable',vx='grp',ng='grptitle')
cover('shift.absent.set',vx='grpid grprename',ng='grp',b='grppar')
cover('shift.configured.set',vsh='grprename grppar')
cover('shift.configured.remove',vrx='wdelete')
ent('participant','Bosqich ishtirokchisi','order × stage × (actor_role,ref)','Queue log va session bo‘yicha projected StageParticipant','Bir nechta run bo‘lsa kuchliroq holat ustun. Operator uchun Stop audit va haqiqiy owner bir xil bo‘lishi shart emas.','people peoplehttp','Starter/Resume va worker hodisalari odamni tarixga kiritadi. Hozirgi ishlash, pauza, muzlash yoki qatnashgan ko‘rinishi qayta hisoblanadi.','session worker assignment stage')
sts('participant',"""participated Mos log yoki completed bor, ustun joriy ish yo‘q.
stopped Frozen mavjud, working va paused yo‘q.
paused Paused yoki roll_detached mavjud, working yo‘q.
working Kamida bitta active session shu ishchiniki.""",'people','derived')
facet('participant','starter','working paused stopped participated','Start logi personga tegishli','Keyingi guest operator yoki administrator approval boshlovchi sifatida yozilmaydi.','people','peoplet')
guard('participant','Aniq order, stage va apparat yoki yagona legacy moslik. Logda Start/Resume, yoxud role worker bo‘lganda Pause, Detach, Merge, RollComplete, Complete. Ustuvorlik working > paused > stopped > participated.','people peoplehttp','Noaniq eski hodisa chiqariladi.','peoplet peoplelegacy')
for a,m,trg in [('take','participated,paused,working>working','Shu xodim ishlashni boshlashi yoki davom ettirishi'),('stop','working>paused','Pauza'),('freeze','working,paused>stopped','Muzlatish'),('release','stopped>paused','Qayta navbatga qo‘yish'),('leave','working,paused>participated','Boshqa xodim oldi yoki ish tugadi')]:
    action('participant',a,m,trg,'derived','Bitta joriy mos run va avvaldan tarixda ishtirok bor deb olingan. Bir nechta run bo‘lsa state_rank. GET uchun AdminAccess.','participant','people peoplehttp qstop resume output','DBga mustaqil write yo‘q. Log va oxirgi run qayta o‘qiladi.','session worker',hist='Birinchi qatnashgan vaqt, started va ism. Admin issue approval operator qatorini yaratmaydi.',flow='participants',other='-',back='Read-only.')
cover('participant.working.leave',vx='peoplet')
link('assignment','session','Scope almashdi','Kelgusi amalda ruxsat qayta tekshiriladi, session owner yozuvi avtomatik o‘zgarmaydi.','authhttp rmhttp qpermit','rmwork')
link('shift','session','Shift PUT','Guruh a’zosi va accounting o‘zgaradi. Session mutatsiyasi topilmadi.','grouphttp groupdb qexec','grp')
link('session','participant','Resume va Finish','So‘nggi ijrochi va ishtirok tarixi ajraladi.','people resume output','peoplet')
inv('operator','Rezka master reassignment faol ishlayotgan apparatni aynan shu worker scope idan ololmaydi.','assignment session worker','assignment.*.cut_remove assignment.*.cut_add','Oldingi cut ro‘yxati va active run filter Some(removed).','Umumiy PUT huquqi boshqacha. Guruh almashtirish yetarli emas.','rmhttp openworker authhttp','rmwork rmassign','Bir xil workerda umumiy va RM endpointlarini solishtirish.')
inv('shift','Bitta ishchi bir vaqtning o‘zida ikki guruhda saqlanmaydi.','shift worker','shift.*.set shift.*.enable','Case-insensitive ID dedupe, guruh mutatsiyalarini lock, active worker check.','Parallel rename yoki deaktivatsiya bilan to‘qnashuv.','groupn groupdb group','grp grppar wgroup','Bitta workerni bir vaqtda ikki guruhga qo‘shish.')
rev('assignment','Grant scopega uskuna qo‘shadi.','Tahrir yoki delete scope ni olib tashlaydi. RM non-cut va groups ni saqlaydi.','History va session eski workerni saqlaydi. Group va loginni o‘chirish alohida.','RM active runni to‘sadi. Worker delete ochiq checkout va requeued bo‘lmagan open runlarni tekshiradi. Umumiy role PUT uchun shunday shart topilmadi.','RM previous o‘zgarsa conflict, generic PUT yangi ro‘yxatni yozadi. Delete dan keyin fallback va qisman saqlanishni tekshirish lozim.','rmhttp authstore authsvc workerhttp openworker','rmassign rmwork wdelete wblock')
scenario('21','Start → Shift change → Resume','session.empty.start shift.configured.set session.active.resume','Shift change uchun dalilli worker-groups PUT olindi. Group PUT runni paused qilmaydi. Shu sababli active dan Resume rad. Mustaqil avtomatik shift o‘tishi UNKNOWN.','Ega va session o‘sha. Hisob topshirishning laminatsiya amali boshqa oqim.','Haqiqiy Pause yoki temporarydan so‘ng mos ijrochi davom ettiradi.','grouphttp groupdb qstat resume','','Tungi chegara, roster va smena hisobotining o‘zaro ta’siri.',False,True,'grp qmulti')
scenario('22','Start → Operator change → Finish','session.empty.start assignment.none.assign session.active.complete','A Start, B ga qonuniy scope berish. Biriktirish ownerni o‘zgartirmaydi. Oddiy measured Finishda B assigned va resurs shartlari mos bo‘lsa builder actorni yozadi. Handoff yoki freeze alohida.','Start evt A. Yangi natija va session B bilan. Oldingi batchlar qayta yozilmaydi.','WIP qolsa pending. A ga oldingi Cancel Start huquqi qolmaydi.','authhttp qpermit qexec output qstop','','Ikki actor bilan to‘liq ijro va material ownership tekshirilmagan.',False,True,'rpowner freezew')
scenario('change','A boshlaydi → B davom ettiradi → faqat B Re-pause','session.empty.start session.active.detach session.roll_detached.resume session.active.re_pause','Assignment va slot qayta tekshiriladi. Har xil ref yoki rol bo‘lsa eski A ning Re-pause urinishini rad etadi.','A outputi A da, B tomonidan qaytarilgan session B da.','Yana yangi Resume mumkin.','resume rp rpdb','','A→A va A→RM fixturelari bor, RM→A hamda RM→RM to‘liq yo‘q.',True,True,'rpowner rprm')
spec('handover','Haqiqiy Start qilgan A va biriktirilgan B. Rollarni ikkala yo‘nalishda almashtirish.','Pause, B Resume, A Re-pause, B Re-pause, A Resume va Finish.','A ning birinchi re-pause urinishida rad. B qaytarganda B owner qoladi, A ning QR va miqdori saqlanadi. Har resumption yangi ID.','session.empty.start session.active.detach session.roll_detached.resume session.active.re_pause session.active.complete','rp rpdb output')
spec('shift','Tungi jadval, faol A, keyingi smenadagi B.','Group PUT, darhol Resume, keyin alohida fixtureda temporary va B Resume.','PUT runni almashtirmaydi. Birinchi Resume rad. B assigned bo‘lsa va slot bo‘sh bo‘lsa keyingisi clockni saqlaydi.','shift.configured.set session.active.resume session.paused.resume_temp','grouphttp tp rswork')
spec('role_release','Bitta active, bitta paused va bitta requeued fixture.','RM va generic PUT orqali scope ayirish. Xodimni deaktivatsiya qilishda role store xatosini simulyatsiya qilish.','RM faolida conflict. Qolganlar uchun ochiq ish, alias, eski assignment va loginni qayta o‘qish. Qisman o‘zgarishni topish, yangi ijrochi Finishni tekshirish.','assignment.assigned.cut_remove assignment.assigned.revoke worker.active.deactivate session.active.complete','authstore rmhttp workerhttp openworker')
question('role_override','Umumiy role PUT ochiq ish bo‘lsa ham biriktirmani olib tashlashi mumkinmi?','Bitta sessiya uchun ijrochi va ruxsat doirasi ajralib qolishi mumkin.','rmhttp authhttp openworker')
anomaly('worker_part','reversal_inconsistency','Delete bir bosqichda xato beradi.','Auth session, group, role fayli va worker SQL transaction alohida. Oldingi bosqich uchun umumiy rollback ko‘rinmadi.','Qisman yakunlangan holat amalda takrorlanmadi.','workerhttp authstore workerdb','wdelete','UNKNOWN')
