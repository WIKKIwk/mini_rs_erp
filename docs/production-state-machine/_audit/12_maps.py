ref('mapdef','c:catalog/definition','ProductionMapDefinition','ProductionMapNodeKind','ProductionMapSaved','ProductionTaskDraft','ProductionMapRunResult')
ref('mapedit','c:catalog/service_parts/next_order_number','reject_started_stage_changes','save_map_edit','prepare_map','prepare_map_for_order_edit','upsert_maps_batch')
ref('mapwrite','p:catalog/maps','write_map_tx','mirror_map_graph_tx','reject_order_number_immutable_tx','reject_duplicate_order_number_tx','validate_outstanding_wip_routes_tx')
ref('maplock','c:map_edit',(26,56),(74,146),'validate_locked_stages')
ref('maphttp','a:admin/production_maps_parts/part_01','production_maps',(276,322),'production_map_save_with_order','production_map_auto_open')
ref('saveord','a:admin/production_maps_parts/save_production_map_with_order','save_production_map_with_order',(37,82),(166,235),(239,324))
ref('fork','a:admin/production_maps_template_intent','validate_quick_template_identity','order_creation_identity','replay_order_creation','prepare_template_fork')
ref('atomic','b:postgres_mini_order','create_order_atomic','save_order_tx','save_order_creator_tx','save_template_map_atomic')
ref('atomicmap','b:postgres_production_map','create_order_maps_tx')
ref('restoremap','c:catalog/service_parts/validate_and_normalize_map_apparatus','restore_map','run_map','validate_and_normalize_map_apparatus')
ref('auto','c:automatic','generate','stage_input_widths','best_frame_groups','best_layout_groups')
ref('compile','c:compiler/mod','compile_map')
ref('mapvalid','c:compiler/validation','validate_map','validate_rezka_frame_groups','validate_apparatus_identity',(92,121))
ref('dag','c:compiler/graph','topological_order')
ref('runner','c:compiler/runner','run_map_with_variables',(56,126),'node_qty')
ref('route','c:wip_route','production_map_fingerprint','actionable_wip','resolve_wip_input_route_projected','validate_map_wip_routes','route_error_code')
ref('pend','l:pending_orders','PendingOrder','validate','merge_completion')
ref('pendb','p:pending_orders','create','list','complete',(96,161))
ref('pentg','e:src/telegram/service_parts/part_02','persist_pending_order')
ref('penhttp','a:admin/production_maps_pending_order','complete_pending_order',(39,93))
ref('penddl','g:111',1)
ref('orderedit','l:order_edit','check_queue_position','validate_material_edit','calculation_map_changed','print_preflight_requires_recheck')
ref('editdb','b:postgres_mini_order/order_edit','load_source','check_eligible','check_queues','save',(438,496),'apply_scanned_roll_plan')
ref('edithttp','a:admin/production_maps_order_edit','production_map_order_edit','production_map_order_document_number',(165,225))
ref('docnum','b:postgres_mini_order/document_number','read','update','save_tx')
group('c:tests/compile_run',"""opcompile 34 Node → ordered operations.
oploc 52 Location task draft yaratmaydi.
opcycle 98 Sikl rad.
opformula 110 Noto‘g‘ri formula rad.
opframe 126 Frame groups validation.
oprun 159 Formula va vazifa loyihalari.
opbranch 175 Condition tanlangan shoxdan yuradi.
opvar 189 Runtime qiymatlari bilan tarmoq.
opwait 217 O‘zgaruvchi yetmasa awaiting javobi.
opqty 234 Musbat bo‘lmagan node qty rad.""")
group('c:tests/map_edit',"""editflag 23 Eski map save bobina sozlamasini saqlaydi.
editfuture 75 Kelgusi bosqich tahriri mumkin, boshlanganini o‘zgartirish rad.
editrepeat 140 Occurrence bo‘yicha lock, legacy fallback.
editclosed 192 Queue qatori bo‘lmasa ham completed session stage ni himoyalaydi.
editmove 228 Pending move map guard ishlatadi.
editwidth 257 Mos bo‘lmagan o‘lchamlar bilan pending move rad.
editsel 278 Unassigned alternative pending move bilan tanlanadi.""",'memory')
group('c:tests/print_dispatch',"""dispatch 134 Yagona nomzod assigned bo‘lmasa ham Start.
dispatch2 190 Tanlash, ko‘chirish va orqaga qaytish downstream cooperationni buzmaydi.
dispatch3 227 Faqat assigned bosma Start.
dispatch4 321 Direct va yakka Flexo yashirilmaydi.""",'memory')
group('c:automatic/tests',"""autoone 115 Bitta qatlam texnologiya va final kesish.
autosplit 141 Oversize Flexo split va kenglik.
autocold 218 Cold glue va paket yo‘li.
autono 233 Nomzod yoki limit yo‘q bo‘lsa rad.
autolak 248 Metal va lak routing.""")
group('l:order_edit/tests',"""edithead 57 Initial head yoki first actionable da blok.
editdown 40 Keyingi apparatdagi head to‘siq emas.
editalt 81 Faqat initial nomzodlar.
editkg 112 Kg o‘zgarishi va incompatible qatlam rad.
editcalc 188 Generic map editor calculation ni o‘zgartirmaydi.""")
tst('editmat','l:order_edit/material_tests',43,'Material ulangan oilaning qatlamlari lock.')
group('l:pending_orders',"""pendv 135 Telegram o‘lchamlar va identifikatorlar.
pendmerge 155 To‘ldirishda order identity saqlanadi.
pendimg 216 Prefill rasmni tozalash yoki almashtirish mumkin.""")
group('e:src/http/admin_route_tests/pending_orders',"""pendno 13 Ishchiga pending list, image va completion rad.
pendpg 49 Atomar completion va isolation.""",'integration')
group('e:src/http/admin_route_tests/production_map_save_order',"""creator 33 Creator authenticated principaldan.
createbad 86 Rulon-only uchun paket rad.
createsave 139 Order va template saqlanadi.
createauto 298 Avtomatik yo‘nalish va order.
createframe 502 Yangi order rezka kadr snapshot.
createfail 611 DB muvaffaqiyatsiz bo‘lsa rad.
createcalc 665 Persisted order hisob talab qiladi.
createfields 688 Maydonlar template bo‘yicha.
createclone 842 Clone alohida quick templatega aylanmaydi.
createdup 904 Duplicate code rad.
seqapi 1025 Version, retry va qat’iy input.
createimmut 1325 Ochiq order raqami o‘zgarmaydi.
createundo 1368 Template xatosida map rollback.""",'http')
tst('editpg','b:postgres_mini_order/order_edit/tests',267,'Order edit atomar saqlash, history va races, preflight recheck va material shartlari.','postgres')
role('creator','Admin, brigader, ProductionOrderCreate vakolatli ijrochi, Sales boundary','AdminAccess | ProductionMapManage | ProductionOrderCreate va route scope','Authenticated principal, owner_key va template identity','Canonical apparatlar, combo va order turi','Hisoblangan qatlam va o‘lchamlar.','maphttp saveord fork')
role('editor','Xarita muharriri','GET/PUT auth va AdminAccess | ProductionMapManage | ProductionMapEdit, Sales yangi mapga cheklangan','Map ID, expected_revision talab qilingan tarmoqda','Locked occurrence va incoming edge','Amaldagi WIP yo‘li saqlanishi kerak.','maphttp maplock')
role('oeditor','Buyurtma muharriri','AdminAccess | ProductionMapManage | ProductionOrderEdit va rol yo‘li','Original map, template, revision','Ochilgan orderning initial queue pozitsiyasi','Material link cheklovlari.','edithttp editdb')
role('pending','Telegram buyurtma beruvchi chegarasi','Telegram service orqali pending ingress','telegram_user_id va reserved order_number','Hali uskuna ishga tushmaydi.','Material qatlamlari shablonda.','pentg pend pendb')
guard('map_create','Valid map, yagona order raqami. Production orders yoqilgan yangi sheet uchun hisob, mos template_action, combo, owner va kerak bo‘lsa fingerprint. Sales oddiy PUT bilan yangi xarita ocholmaydi.','maphttp saveord fork atomic mapwrite','DuplicateOrderNumber / identity conflict / hisob xatosi','createbad createcalc createdup createfail')
guard('compile','ID, product_code, title. Yagona Start va End, takrorlanmas node, edge manzil, location, formula, condition true+false, dynamic frame guruhlari, apparatus ID va siklsiz tartib.','mapvalid dag compile','ProductionMapError ning tegishli validation varianti.','opcycle opformula opframe opcompile')
guard('edit_map','Calculation maydonlari opened order uchun locked. Revision berilsa fingerprint mos. Ishlangan node, incoming edge, group, mahsulotlar va live WIP marshruti saqlanadi. Legacy apparatus-only dalil barcha occurrence ni qulflaydi.','mapedit maplock route mapwrite orderedit','MapEditConflict / StartedProductionMapStageLocked / OpenedOrderCalculationLocked / WipRouteChanged','editfuture editrepeat editclosed editcalc editmove')
guard('edit_order','released va lifecycle_version=0, activity tables toza. Assignment material available va musbat, reservedsiz. Zero-delta available order link/unlink istisno. Initial head va first_actionable rad. Running/passed preflight alohida. Original identity, revision va material policy mos.','editdb orderedit edithttp','OrderEditError::Locked yoki Conflict','editdown edithead editalt editmat editkg editpg')
guard('autoroute','Template va katalog profili, qatlam, texnologiya, en, rang sig‘imi, kadrlar va tanlangan yo‘l bo‘yicha nomzod bor.','auto maphttp','Yaroqsiz yoki bo‘sh marshrut rad.','autono autosplit autocold autoone')

ent('map','Production Map','mini_production_maps.id va node/edge identity','map_json, mirror graph, order_id, order_number, updated_at va fingerprint','template- prefiksli xarita queue ga kirmaydi. Qolganlari code, order_number yoki zakaz- orqali visible bo‘ladi. Locked to‘plam alohida. Map qatori order lifecycle qiymatlarini ham tutadi.','mapdef mapwrite qselect maplock','Template yoki bevosita order → route tayinlash → stage protection → history bilan saqlash. Delete va fallback kompensatsiya cheklangan.','order sequence stage routing task wip pending_order preflight')
sts('map',"""absent Shu ID bo‘yicha saqlangan xarita yo‘q.|mapwrite|absence
template id template- bilan boshlanadi. Production visibility yo‘q.|qselect fork|derived
hidden Template emas, ID bor. code va order_number bo‘sh, id zakaz- bilan boshlanmaydi.|qselect|derived
visible Template emas va code yoki order_number bor yoxud zakaz-. Bu hali har bir apparatdagi Startga ruxsat degani emas.|qselect|derived""")
facet('map','protected','visible hidden','Session, batch producer/current/consumer, nonpending queue yoki lokal hold asosida locked_nodes bo‘sh emas','Boshlangan node, kiruvchi aloqalar, alternative guruhi va products himoyalangan. Yaroqli keyingi qism o‘zgarishi mumkin.','maplock mapedit','editfuture editrepeat editclosed')
facet('map','numbered','visible','!template va order_number trim bo‘sh emas','Calculation maydonlarining generic edit orqali almashuvi blok.','mapedit orderedit','editcalc')
facet('map','option','visible','duplicate_rezka_labels, include_bobina_in_net va standard_print_side nullable','Yo‘q maydon bilan false bir xil yozuv emas. Generic update eski bayroqlarni saqlaydi. Maxsus kesish sozlamalarida alohida tekshiruv.','mapwrite mapedit rmhttp','editflag rmflags')
facet('map','draft','absent','Kirish requestidagi map.id zakaz-draft- bilan boshlanadi','Owner va draft ID receipt. template.saved_at olib tashlab SHA256. Bu hali persisted lifecycle status emas.','fork atomic')
action('map','template','absent,template>template','Saqlash, update, fork yoki recover','creator','Yangi ID yoki shu egaga mos template, template_action va source identity. Fork boshqa ID oladi.','compile','saveord fork mapedit atomic mapwrite','Template map va bog‘liq calculation saqlanadi.','task',add='Yangi bo‘lsa template-* map va quick template',upd='Map, graph, zaruratda template',hist='Original clone source qoladi. Recovery original orderni qayta yaratmaydi.',side='Visible navbatga qo‘shilmaydi.',flow='create',other='-',back='Noto‘g‘ri saqlash fallbackda restore_map.')
action('map','open','absent>visible','save-with-order yoki pending completion','creator','Hisob va mos map, yangi ID. Draft retry owner+key+fingerprint. Template manba bo‘lsa alohida ID bilan clone.','map_create compile','saveord maphttp fork mapedit atomic atomicmap mapwrite penhttp pendb','Enabled storeda order, map va ma’lumotlar bitta transaction.','order pending_order sequence routing',add='mini_production_maps, mini_orders, creator, graph, ixtiyoriy template, document va receipt',hist='Order yaratuvchisi principal. Order number qayta yozilmaydi.',side='Live. Sheet yuborish commitdan alohida.',flow='create pending_complete',other='D',deny='Ayni mavjud map IDni ikkinchi yangi order sifatida yaratib bo‘lmaydi. Edit va retry alohida.',replay='Owner + zakaz-draft-* + teng fingerprint oldingi response. Boshqa payload conflict.',back='Delete uchun blockerlar, pending manba completioni alohida.')
action('map','generate','absent>visible','auto-open','creator','Yangi order uchun avtomatik graph, supported yo‘l.','map_create autoroute compile','auto maphttp saveord atomic','Avval route yaratiladi, so‘ng with-order saqlash.','order routing stage',add='Yangi order va map node/edge',hist='Creator va hisob.',side='Live, yangi order navbatga nomzod.',flow='auto',other='-')
action('map','save','absent>template:template absent>hidden:internal absent>visible:queue template,hidden,visible>= hidden>visible:publish','Map PUT','editor','Saqlangan ID bor bo‘lsa expected_revision berilishi mumkin. Yangi sheet production_orders enabled bo‘lsa with-order talab qilinadi. Natija prefix va visibilityga qarab.','compile edit_map','maphttp mapedit mapwrite maplock route qselect','Map va graph yangilanadi. Generic yo‘lda standard_print_side qayta yozilmaydi.','routing wip sequence',add='Yangi bo‘lsa map va graph',upd='map_json, mirror nodes/edges, tahrir vaqti',hist='Boshlangan tarixga tegishli locked dalillar saqlanadi.',side='Live, yangilangan fingerprint yoki MapSaved.',flow='map',back='Avvalgi versiyani qo‘lda saqlash ham yangi guardlarga bo‘ysunadi.')
action('map','edit_order','visible>=','Maxsus order-edit PUT','oeditor','Order asl hisob, route va identity bilan mos, pristine.','edit_order compile','orderedit edithttp editdb mapedit','Alohida lock ostida map, calculation_revision va audit. updated_at tartibni saqlash uchun tiklanadi.','order preflight material',upd='mini_orders, map va zarur bo‘lsa hold',hist='Before, after, revision, actor va restrictions.',side='Printga ta’sir etsa running, revision++. Faqat kg o‘zgarsa tasdiq qoladi.',flow='edit',other='D',deny='Ochiq numbered order va yaroqli calculation manbasi kerak.',back='Yangi original va revision bilan yana tahrir.')
action('map','delete','visible>absent','order-control delete','mgr','Early close, preflight, boshlang‘ich navbat, ish, raw va opening guardlari hamda reference constraintlar.','order_delete','controlsvc delmap capddl','Lock, navbatdan chiqarish, map va linked mini_order ni delete, transaction error bo‘lsa rollback.','order sequence queue',delete='Queue qatorlari, map ID, bog‘langan mini_orders',upd='mini_queue_sequences',hist='Early close uchun taqiqlangan.',flow='control',other='?')
action('map','compensate','visible,template,hidden>absent:new visible,template,hidden>=:existing','Fallback saqlashda template store xatosi','derived','DB atomar tarmoqdan tashqari fallback yo‘lida alohida upsert qilingan.','compile','saveord restoremap delmap mapwrite','Previous bo‘lsa put_map, bo‘lmasa delete_map. Rollback xatosi loglanadi.','order sequence',upd='Oldingi map bo‘lsa qayta write',delete='Avval bo‘lmagan ID uchun map',hist='Oldingi map nusxasi ishlatiladi. Ikki write bitta transaction emas.',flow='create',other='-',reverse=True,back='Avtomatik qayta urinish topilmadi.')
action('preflight','edit_spec','passed,running>running','Hisobdagi printga tegishli o‘zgarish','oeditor','Order edit ruxsatli va print_preflight_requires_recheck. Faqat quantity bo‘lsa bu trigger yo‘q.','edit_order','orderedit editdb edithttp','Rangni qayta sinash, ayni hold ID va queue.','map queue order',upd='revision++, actor, status=running',hist='Edit auditi',flow='edit',other='-',reverse=True,back='Yangi revision bilan passed.')
cover('map.absent.open order.absent.release',vsxa='createsave creator createframe createfields createclone pendpg',ng='createbad createcalc createdup createfail')
cover('map.absent.generate',vxa='createauto',g='autoone autosplit autocold',ng='autono')
cover('map.visible.save',vxh='editfuture editflag',ng='editclosed editrepeat createimmut')
cover('map.visible.edit_order',vsxh='editpg',ng='edithead editalt editmat',g='editdown editkg')
cover('preflight.passed.edit_spec',vrxh='editpg')
cover('map.visible.compensate.new',vrx='createundo')
cover('map.visible.delete',ng='del delhead delmat delop')
cover('routing.unselected.move',vx='editsel')
cover('routing.pending.move',vx='dispatch2',ng='editwidth')
cover('routing.pending.start',vg='dispatch dispatch3')
cover('sequence.listed.move',vad='seqapi')
addrefs('order.*.release order.*.delete','atomic atomicmap delmap saveord capddl')
events['EVENT-ORDER-RELEASE']['scope']='SCOPE-CREATOR'

ent('pending_order','Telegramdan chala buyurtma','zakaz- va 4 raqam','mini_pending_orders.completion_json, completed_at, payload_json, image_body','Completion yozilmaguncha map va ishlab chiqarish queue yo‘q. Telegram yuborish holatini ishlab chiqarish orderi bilan tenglashtirmaslik kerak.','pend pendb penddl pentg','Qabul → to‘ldirish → atomar buyurtma va template yaratish. Bir ID qayta ochilmaydi.','order map')
sts('pending_order',"""none Kirish ID mavjud emas.|pendb|absence
waiting completion_json IS NULL va rasm saqlangan.
completed completion_json va completed_at berilgan. Pending listdan chiqadi.|pendb|stored|IMPLEMENTED|row""",'pendb')
guard('pending','4 ASCII raqam, mos ID, Telegram user va template identity. rulon/paket/flexo, musbat kg va kadr o‘lchamlari, butun frame_count, qatlam va rasm.','pend pendb pentg','Invalid yoki owner conflict','pendv pendpg')
guard('pending_finish','Reserved identity o‘zgarmaydi, row FOR UPDATE. Yangi map ID bo‘sh bo‘lishi, oldingi completion bo‘lsa oldingi javob.','penhttp pendb pend','Conflict yoki saqlangan javob','pendmerge pendimg pendpg')
action('pending_order','intake','none>waiting','Telegram orqali persist_pending_order','pending','Valid kirish.','pending','pentg pend pendb','Tasvir bilan pending yoziladi.','order',add='mini_pending_orders',hist='Telegram owner va vaqt',side='Pending listga kiradi.',other='-',flow='pending_intake',replay='Id to‘qnashganda existing owner mos bo‘lsa eski row, boshqa ega conflict.')
action('pending_order','complete','waiting>completed','with-order pending_order_id','creator','Template, output xarita va tasdiqlangan identity.','pending_finish compile','penhttp pendb saveord atomic','Transaction ichida order, map, template va completion.','map order sequence',add='Buyurtma va template xaritasi, quick template, creator, ixtiyoriy image va hujjat raqami',upd='completion_json, completed_at',hist='Asl reserved raqam va template ID saqlanadi.',side='Yangi bo‘lsa live, sheet append alohida. Ikkinchi bot notification yo‘q.',flow='pending_complete',other='D',deny='Shu IDdan yana yangi order ochilmaydi yoki yozuv yo‘q.',replay='Mavjud completion qaytadi.')
cover('pending_order.none.intake',vx='pendpg',ng='pendv')
cover('pending_order.waiting.complete',vxah='pendpg',g='pendmerge pendimg',n='pendno')
pair('pendpg','pending_order.none.intake pending_order.waiting.complete')
ent('task','ProductionTaskDraft va hisob natijasi','map_id × hisob chaqiruvi, task.order va node_id','ProductionMapRunResult.tasks, visited_node_ids, awaiting_node_id, awaiting_variable, awaiting_expression','Run dagi vazifa hisob natijasidir. DBda mustaqil assigned/running status writeri topilmadi. Fizik ish session va queue orqali, supply tasks alohida projection orqali.','runner movhttp mapdef restoremap','Request → oraliq awaiting yoki yakuniy hisoblangan draftlar. Missing variable bilan yangi request boshidan ishlaydi.','map')
sts('task',"""input Valid xarita va order_qty so‘rovi, hisob hali qaytmagan.|movhttp restoremap|transient
awaiting Condition ichida UnknownFormulaVariable berilganda oldingi tasks va visited ro‘yxati bilan javob.
computed awaiting_node_id bo‘sh. Haqiqiy session yoki sarf yaratilmaydi.""",'runner','response')
guard('run_map','order_qty > 0, map_id yoki product_code bo‘yicha birinchi mos map. Har task qty finite va >0. Condition missing variable oraliq natija, boshqa formula xatosi rad.','restoremap runner compile','InvalidOrderQty / MapNotFound yoki formula xatosi','opwait opvar opqty')
action('task','run','input,awaiting,computed>computed:ready input,awaiting,computed>awaiting:missing','production-maps/run','mgr','Har safar yangi hisob. ready uchun kerakli o‘zgaruvchilar, missing uchun Condition da noma’lum qiymat.','run_map compile','restoremap runner mapvalid dag movhttp','Read-only. Startdan chiqib Condition branch yoki birinchi edge tanlanadi.','map',side='Material, Apparatus, KkProduct, Task, Wait va Output uchun draft. Location vazifa yaratmaydi.',flow='run',back='Yangi hisob, persist qilingan task rollback yo‘q.')
cover('task.input.run.ready',v='oprun opbranch opvar oploc',ng='opqty opcycle opformula')
cover('task.input.run.missing',v='opwait')
anomaly('run_graph','ambiguous','Yagona Start va End, Startdan ikkita oddiy chiquvchi edge yoki yo‘lda uzilish.','Topological sort siklni rad etadi. Validator umumiy bog‘liqlik va bitta normal outgoing shartini qo‘ymaydi. Runner birinchi edge bo‘ylab yuradi yoki edge bo‘lmasa break.','Bir qator parallel nomzodlar atayin shunday. Qaysi graph biznes uchun noto‘g‘ri ekanligi UNKNOWN.','dag mapvalid runner','opcycle opbranch')
inv('graph','Har save uchun node va edge identity mos, sikl yo‘q va bajarilgan bosqichga tegishli yo‘l himoyalanadi.','map stage wip','map.*.save map.*.open map.*.edit_order routing.*.move','compile_map, validate_locked_stages, validate_map_wip_routes.','expected_revision bo‘lmasa xizmatdagi stage lockdan keyin transaction faqat outstandingni tekshirishi mumkin. Pending move ham sequence compare qiladi.','mapedit mapwrite maplock route movedb','opcycle editrepeat editclosed editfuture movestale','Ikki xizmatda Start va legacy map edit, output hali yo‘q bo‘lgan vaqtda.')
inv('order_create','Ayni owner va zakaz-draft kaliti yangi orderni ikki marta ochmaydi.','map order pending_order','map.*.open map.*.generate order.*.release','Owner lock, receipt fingerprint, transaction. Pending uchun completion lock bilan alohida.','Oddiy map PUT yoki fixed ID ayni idempotency emas. Receipt va map delete bog‘lanishini tekshirish zarur.','fork atomic saveord pendb','','Ayni draft, bir xil va farqli payload, parallel klient, retry after delete.')
rev('map_save','Fallbackda template bilan birga map avval saqlanadi.','Template upsert xatosida oldingi template map va order map alohida restore yoki delete.','Oldingi API javobi log error bilan tugaydi. PG enabled atomar create transaction esa xatoda commit qilmaydi.','Compensation o‘zi constraint yoki keyingi yozuv bilan to‘qnashishi mumkin.','Asosiy retry draft receipt mavjud bo‘lsa saqlangan javob. Alternativ restore ikki marta bir xil bo‘lishi isbotlanmagan.','saveord restoremap atomic mapwrite','createundo createfail')
link('map','preflight','Order-edit','print_preflight_requires_recheck rost bo‘lsa hold running, revision++.','editdb orderedit','editpg')
link('map','wip','Stage edit','Waiting yoki in_use manba va yo‘nalishlarini qulflab tekshiradi.','mapwrite route','editfuture')
link('pending_order','map','complete','Yangi map yaratadi. Waiting faqat Telegram intake.','pendb penhttp','pendpg')
finding('delete_reservation','P2','Reja bekor qilingandan keyin ham order delete constrainti qoladi','Boshlanmagan, navbat boshida bo‘lmagan buyurtma uchun plan → schedule cancel → delete.','Service delete blockerlarida schedule yo‘q. Cancel rowni saqlaydi. 0034 FK order_id ON DELETE RESTRICT. delete_map_by_id bu qatorni olib tashlamaydi va SQL xatosini StoreFailed qiladi.','Tarixni saqlash uchun delete rad bo‘lishi mumkin. Sabab sifatida qaysi blocker qaytishi kerakligi UNKNOWN.','Rol uchun tushunarsiz store xatosi. DB tranzaksiyasi queue va mapni qisman o‘chirmasligi kerak.','capddl capdb delmap controlsvc','capcancel del')
spec('delete_reservation','Ish boshlanmagan, initial navbatda ikkinchi, faqat cancelled rezerv.','Oddiy order-control delete.','FK radini, map va navbat rollbackini va qaytgan sababni tekshirish. Yaqin nazoratda rezervsiz order delete mumkin bo‘lsin.','order.released.delete schedule.planned.cancel','capddl capdb delmap','P2')
spec('map_race','Yo‘nalish pending, qo‘lda tahrir uchun olingan map.','Boshqa process Start qilsin. Legacy va revisionli save ni alohida tekshirish.','Started node, identity va kiruvchi yo‘llar saqlanadi. Stale commitni qaytarish yoki conflict.','map.visible.save queue.pending.start','maplock mapwrite qtx')
spec('draft','Bir egada zakaz-draft ID.','Ikki parallel teng create, keyin shu ID bilan boshqa parametr, keyin delete dan so‘ng retry.','Teng requestga bitta order, boshqa parametr conflict. Delete dan so‘ng stale receipt eski order mavjud deb ko‘rsatmasligini tekshirish.','map.absent.open order.released.delete','fork atomic delmap')
