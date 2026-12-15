ref('padapi','h:paddons','production_map_active_paddon','production_map_paddons','production_map_paddon_detail','production_map_paddon_qr_report','production_map_paddon_qr_print','ensure_paddon_access','require_paddon_visible')
ref('padcrud','h:paddons_parts/production_map_paddon_create','production_map_paddon_create','production_map_paddon_delete','production_map_paddon_item_add','production_map_paddon_items_add','production_map_paddon_item_remove','production_map_paddon_items_remove','resolve_progress_batch_id')
ref('padlockapi','h:paddon_print_lock','production_map_paddon_unlock','assigned_cut_apparatuses','production_map_paddon_print_confirm','production_map_paddon_next')
ref('padtransfer','h:paddon_transfer','production_map_paddon_items_transfer')
ref('padsetapi','h:paddon_management','production_map_paddon_management_settings')
ref('padmain','c:paddon/service','normalize_paddon_batch_ids','transfer_paddon_items_with_scope','update_paddon_settings','visible_paddons_for_apparatus','ensure_paddon_visible','set_active_rezka_paddon','create_paddon_for_apparatus','confirm_paddon_print','remove_paddon_items')
ref('padtypes','c:paddon/types','PaddonSummary','PaddonSnapshot','PaddonManagementSettings','paddon_unlock_actor_allowed')
ref('padbase','p:paddon/helpers','load_snapshot_by_code',(124,145),(168,180),'create_paddon_tx','lock_paddon')
ref('padadd','p:paddon/helpers',(350,424))
ref('padmove','p:paddon/movement','ensure_apparatus_access','ensure_visible','load_available_scoped',(90,154),'enforce_roll_kind','lock_movable_roll')
ref('padx','p:paddon/transfer','transfer',(47,109))
ref('padremove','p:paddon/helpers_parts/remove_paddon_items',(1,52))
ref('padout','p:paddon/output_assignment','lock_for_output','selection_for_output','assign_outputs')
ref('padactive','p:paddon/active',(6,15),'lock_scope','load','load_for_output','save')
ref('paddel','p:paddon/delete','delete_paddon',(13,51))
ref('padlock','p:paddon/print_lock','can_unlock',(37,72),(77,114))
ref('padnew','p:paddon/print_lock',(120,173))
ref('padset','p:paddon/management','load','lock_enabled','update')
ref('padweight','c:paddon/weights','validate_batch_bobina','audited_kg_changed','product_weights','set_totals')
ref('padwdb','p:paddon/weights','correction_gross','enrich_receipt')
ref('padrcv','c:paddon/receive','validate_paddon_receiving_items',(50,89),(103,149),'validate_receipt_retry')
ref('padrcvdb','p:paddon/receipts','commit',(80,129),'insert_paddon_inventory_events','insert_paddon_receipt_lines','validate_paddon_receipt_lines')
ref('padwh','h:wip','werka_paddon_preview','werka_paddon_receive')
ref('padold','g:44',14,(18,33))
ref('padddl','g:45',(50,54))
ref('padfk','g:139',(1,14))
ref('padselect','g:125',(1,6))
ref('padsetting1','g:140',(1,7))
ref('padsetting2','g:141',(1,5))
ref('padledger','g:118',(34,46))
group('c:paddon/service',"""padids 346 Trim va takror ID.
padlimit 360 Bo‘sh yoki 500 dan ortiq rad.""")
group('c:paddon/weights',"""pgross 108 Gross va finished kg boshqa qiymat.
ptare 115 Aniqlik va noma’lum bobina.
ptarecorr 134 Tuzatilgan gross bilan tara tekshiriladi.
pnet 157 Missing gross yoki core.
psold 167 Tara sotilsa netga kiradi.
pzero 180 Bo‘sh 0 va duplicate bitta.
ppartial 189 Qisman vazn total bo‘lmaydi.
pdecimal 200 Olti xona aniqligi.
pinvalid 215 Tara grossdan katta.
paudit 223 Correction qaysi kgni o‘zgartirdi.
pgrossfix 242 Haqiqiy kg tahriri grossni sinxron qiladi.
pmicro 264 Gross 0 va juda kichik son.
premoved 276 Removed correction va zero tare.
pover 286 Overflow unknown.""")
def httptests(module,lines):group('e:src/http/admin_route_tests/'+module,lines,'http')
httptests('active_paddon',"""paddelete 7 Delete access va input.
padshared 43 Bir foydalanuvchida ikki client bir tanlov.
padcut 142 Cut emas, rad.
padsplit 158 Alohida apparatlar bo‘yicha inventar va preference.""")
httptests('paddon_unlock','padunlock 7 Qulflagan worker va erkin rejim bilan ochish.')
httptests('paddon_visibility','padvisible 7 Creator, sharingni yoqish va o‘chirish.')
httptests('paddon_management','padmanaged 6 Default off, ruxsatli almashish.')
httptests('paddon_cross_apparatus','padmulti 57 Server scope, candidate list va bir nechta apparat.')
httptests('paddon_qr_print',"""padprint 154 Authenticated reprint paddonni o‘zgartirmaydi.
padprintbad 221 Noto‘g‘ri sessiya rad.
padprintcode 259 Yo‘q yoki noto‘g‘ri QR rad.
padprintcut 308 Printdan keyin yopish faqat ruxsatli Cut operatorga taklif.""")
httptests('werka_paddon_receipt',"""padwa 8 Aniq rol va auth.
padwb 33 Begona ombor lookupdan avval rad.""")
group('t:active_paddon_snapshot_cache',"""padpref 257 Tanlovni yozish, qayta tanlash va tozalash umumiy snapshotni buzmaydi.
padprefscope 314 Role, ref va apparatus alohida.
padprefbad 359 Rad etish eski tanlovni saqlaydi.""",'memory')
tst('padpg','p:paddon/active',114,'PG actor scope va eskirgan client o‘rniga saqlangan tanlov.','postgres')
role('pallet','Admin workspace, rezka master yoki operator','AdminAccess | ProductionMapManage | ApparatusQueueManage, route bo‘yicha.','Aparatchi uchun creator yoki worker_visibility_enabled.','Operator uchun aniq biriktirilgan Cut. Admin workspace tegishli istisno.','Location, code yoki batch ro‘yxati amal bo‘yicha.','padapi padcrud padmain')
role('palseal','Yopish huquqi bor operator','ApparatusQueueManage va assigned Cut ro‘yxati bo‘sh emas.','Paddon visibility. Successor actor.role va ref bilan alohida.','Successor assigned target apparati bilan bir xil.','Code, lock holati.','padlockapi padapi padnew')
role('paltransfer','Admin, brigader, aparatchi, rezka master','AdminAccess | ApparatusQueueManage va role scope.','Aparatchi erkin rejimdan tashqarida ikkala paddon egasi. Ikkalasi ham ko‘rinishi kerak.','Operatorning manba, maqsad va asl batch apparati ruxsatli.','Kutayotgan, qabul qilinmagan, oddiy rulon.','padtransfer padx padmain')
role('palset','Admin, brigader, rezka master','AdminAccess | RezkaMasterAccess va manager yoki RM.','Ref majburiy.','Global singleton.','Kamida bitta qiymat.','padsetapi padmain padset')
role('palprint','Autentifikatsiyadan o‘tgan foydalanuvchi','Session va route scope, paddon access.','Operatorlarga creator/visibility filtri.','Operatorlarda Cut apparat tekshiruvi.','Mavjud code.','padapi')
guard('padnew','Cut apparatus scope, location ≤160, note ≤500 bayt. Yangi besh xonali kod, sequence 99999 gacha.','padmain padbase padddl padcrud','PaddonInvalidInput yoki PaddonCodeExhausted.','padcut')
guard('padtouch','Receipt yo‘q va locked_at NULL. Qo‘shish va olishda bo‘sh bo‘lmagan, normalizatsiyadan keyin 1…500 ta unikal batch.','padmain padbase padadd padremove','PaddonLocked, AlreadyReceived yoki invalid.','padids padlimit padmulti')
guard('padbatch','Rulon waiting yoki peremotka, stock yoki received belgisi yo‘q. Bitta paddon ichida faqat bir tur. Free movement oddiy rulonning boshqa ochiq manbadan ko‘chishiga ham ruxsat beradi.','padmove padadd padold','PaddonItemAlreadyAssigned yoki PaddonRollKindConflict.','padmulti')
guard('padx','Ikkita turli ochiq paddon. Named source qayta tekshiriladi. Faqat waiting va stock markersiz, peremotka emas. Ruxsat va erkin ko‘chirish sozlamasi.','padtransfer padx padmove','PaddonTransferForbidden yoki item rad.','padmulti')
guard('padunlock','Received emas. Qulflangan bo‘lsa ref hamda admin/brigader/RM, free_movement yoki qulflagan aparatchi.','padlock padtypes padlockapi','PaddonUnlockForbidden yoki AlreadyReceived.','padunlock')
guard('padselect','Cut, rol va ref, apparat aynan bir xil, visible, qulf va receipt yo‘q, peremotkasiz. Bo‘sh code tanlovni bo‘shatadi.','padapi padactive padmain','PaddonLocked, invalid, topilmadi yoki kind conflict.','padprefbad padpg padcut padsplit')
guard('paddel','Ishlatilmagan, timestamp o‘zgarmagan, lock, receipt, hatto removed a’zolik, receipt line va movement yo‘q. Successor FK ham to‘sishi mumkin.','paddel padfk padselect','PaddonDeleteLocked, not found yoki StoreFailed.','paddelete')
guard('padreceip','Assigned ombor, bo‘sh bo‘lmagan snapshot va mos token, sorted expected_batch_ids aynan teng. Har bir target final va waiting. PG barcha batchlarni yana lock va compare qiladi.','padrcv padrcvdb padwh','ReceiptConflict, AlreadyReceived yoki ProgressBatchNotAccepted.','padwa padwb')
guard('padprint','Visible va mavjud code. Confirm uchun mos assigned Cut bor. Print natijasiga bog‘langan token ko‘rinmadi.','padapi padlockapi padlock','Forbidden yoki NotFound.','padprintcut padprintbad padprintcode')
guard('padnet','Aniq gross va tara berilgan bo‘lsa tara grossdan katta emas. PostgreSQL aniqligida.','padweight padwdb frwrite outcorr','BobinaExceedsGross.','ptare ptarecorr pinvalid')
guard('padsucc','Source locked, aynan shu assigned Cut. Oldin yaratilgan successor mavjud bo‘lsa ochiq va shu apparatda.','padnew padlockapi padfk','PaddonLocked yoki invalid.')
def pgtests(module,lines):group('b:tests/'+module,lines,'postgres')
pgtests('paddon_delete','pdelete 5 Faqat untouched o‘chadi. Parallel item va delete.')
pgtests('paddon_unlock','punlock 5 Owner, free movement, receipt va keyingi succession.')
pgtests('paddon_transfer','pxfer 19 Faqat ochiq va ko‘rinadigan paket, atomar ko‘chirish.')
pgtests('paddon_movement','pmove 5 Free movement audit va receiptlar saqlanadi.')
pgtests('paddon_receipt','preceipt 7 Atomic receipt, retry va lock.')
pgtests('paddon_print_lock','plock 14 Ikkinchi confirm, parallel successor, keyingi output yangi paddonda.')
pgtests('paddon_weights','pweight 6 A’zolik, correction, frozen receipt va jami.')
pgtests('paddon_apparatus_scope',"""pscope 10 Backfill ziddiyatli apparatni taxmin qilmaydi.
pselect 50 Output aynan shu apparat tanloviga.""")
pgtests('paddon_cross_apparatus',"""pcross 184 Roll producer va stock identifikatori receipt bilan saqlanadi.
paddback 243 Yechib qayta qo‘shish, scope va provenance.
pdeny 302 Ikkala scope va aralash batchning to‘liq rollbacki.
plone 390 Bitta faol a’zolik va visibility.
preject 481 Qulf, receipt va eligibility.""")
pgtests('rezka_output_paddon','poutput 15 Rezka output va membership bitta commit.')
group('c:tests/brigader',"""palbrig 14 Brigader sozlamalarni yangilaydi, workerga rad.
palunlock 56 Brigader begona paddonni free movement bo‘lmaganda ham ochadi.""",'memory')
httptests('rezka_master','palrm 477 Rezka master order flag va sharingni Cut scope bilan o‘zgartiradi.')
ent('paddon','Rezka paddoni','mini_paddons.id va 5 raqamli code','locked_at, receipt_json, updated_at, mini_paddon_items','0044 dagi open/closed va closed_at 0045 da olib tashlangan. Actual guardlar receipt va lock bilan. Bo‘sh paket har doim o‘chirilmaydi.','padold padddl padbase padtypes padlock padrcvdb','Yaratish → tarkibini yig‘ish → print va ixtiyoriy qulf → qabul. Qulfni yechish mumkin, qabul uchun alohida reversal aniqlanmadi.','membership selection output stock wip')
sts('paddon',"""absent Yozuv yaratilmagan yoki kirimsiz o‘chirilgan.|padbase paddel|absence
open receipt_json va locked_at NULL. can_manage_items=true, scope ham talab etiladi.|padbase padadd
sealed receipt_json NULL, locked_at bor. Yopilsa tanlovlar tozalanadi.|padlock
received receipt_json IS NOT NULL. Qulf bor-yo‘qligidan qat’i nazar membership rad.|padrcvdb padbase|derived|IMPLEMENTED|scope""",kind='derived')
facet('paddon','never_used','open','created_at=updated_at, items va inventory history yo‘q','Delete uchun zarur. Successor reference ham tekshiriladi.','paddel padfk','pdelete')
facet('paddon','emptied','open','item_count=0 lekin removed membership yoki updated_at o‘zgargan','Avval ishlatilgan, delete rad.','paddel padremove','pdelete')
facet('paddon','peremotka','open sealed','contains_peremotka=true','Selection va tayyor qabul rad, oddiy rulon bilan aralashtirib bo‘lmaydi.','padactive padmove padrcv wflow')
facet('paddon','incomplete','open sealed received','total_gross_kg yoki total_net_kg null','Bir a’zoning tegishli o‘lchovi noma’lum bo‘lsa to‘liq bo‘lmagan summaga ishonilmaydi.','padweight padwdb','pnet ppartial pover')
facet('paddon','unscoped','open sealed received','apparatus_id bo‘sh, legacy yoki scoped bo‘lmagan ma’muriy paddon','Operator detail unresolved qaytishi mumkin.','padapi padtypes','pscope')
facet('paddon','received_lock','received','locked_at ham, receipt_json ham bor','Unlock rad. Receive uchun oldin lock bo‘lish sharti topilmadi.','padlock padrcv','punlock')
action('paddon','create','absent>open','Yangi paddon','pallet','Ruxsat va ixtiyoriy apparat. Operatorga Cut kerak.','padnew','padcrud padmain padbase padddl','Sequence +1, open paddon yaratiladi.','selection',add='mini_paddons',hist='Actor, created_at, apparat.',back='Faqat unused delete. Sequence kamaymaydi.',flow='pal_create',other='-',replay='Oddiy create uchun idempotency key topilmadi.')
action('paddon','add','open>= absent,sealed,received>D','Bitta yoki bir nechta QRni qo‘shish','pallet','Ochiq paddon, mos QR.','padtouch padbatch','padcrud padadd padmove padmain','Joriy targetga avval qo‘shilgan a’zo oddiy yo‘lda skip. Erkin harakat yo‘lida avval roll eligibility tekshiriladi.','membership wip',add='membership kerak bo‘lsa',upd='Oldingi membership removed_at va paddonlar updated_at',hist='Oldingi a’zolik o‘chmaydi.',back='Remove yoki yangi transfer.',flow='pal_add',deny='Mavjud ochiq paddon talab etiladi.')
action('paddon','remove','open>= absent,sealed,received>D','Bir yoki ko‘p a’zoni yechish','pallet','Tanlanganlar faol a’zo.','padtouch','padcrud padremove padbase padmove','Barcha ID mos bo‘lgach soft removal. Erkin rejimda lock_movable_roll ham tekshiriladi.','membership wip',upd='removed_at, removed_by, paddon.updated_at',hist='Yechilgan item yozuvi saqlanadi.',back='Yangi membership.',flow='pal_remove',reverse=True,deny='Qulf, receipt yoki topilmadi.')
action('paddon','transfer','open>= absent,sealed,received>D','Boshqa paddonga guruh ko‘chirish','paltransfer','Ikkala tomon birga.','padx','padmain padtransfer padx padmove','Ikki paket qulflanadi, hamma ID to‘g‘ri bo‘lgach ko‘chadi.','membership wip',add='Target memberships',upd='Source removed_at va ikkala updated_at',hist='Manba va target item actorlari.',back='Ikkalasi hali ochiq bo‘lsa qaytma transfer.',flow='pal_transfer',deny='Free movement ham yopilgan yoki qabul qilingan paketga ruxsat bermaydi.')
action('paddon','print','open,sealed,received>= absent>D','QR print yoki reprint','palprint','Access va QR.','padprint','padapi','Printer so‘rovi. Status va tanlov o‘zgarmaydi.','selection',side='can_close_after_print ko‘rinishi mumkin. Printer fizik natijasi UNKNOWN.',flow='pal_print',deny='Mavjud code kerak.')
action('paddon','confirm','open>sealed sealed,received>= absent>D','Chop etishni tasdiqlash','palseal','Alohida confirm. Receipt bo‘lsa received ustunligicha qoladi.','padprint','padlockapi padlock','Yangi confirm locked_at va ownerni belgilaydi. Barcha shu koddagi active tanlovlar NULL.','membership selection',upd='mini_paddons, mini_active_rezka_paddons',hist='Birinchi lock actor saqlanadi.',back='Received bo‘lmasa unlock.',flow='pal_confirm',deny='Code topilmadi.',replay='newly_locked=false. Tanlov yana tozalanadi.')
action('paddon','unlock','sealed>open open>= received,absent>D','Paddon qulfini ochish','pallet','Aynan ko‘rinadigan code.','padunlock','padlock padtypes padlockapi','locked_at va owner tozalanadi. Ochiq bo‘lsa qayta yozmaydi.','selection membership',upd='Paddon lock, updated_at',delete='Source bo‘yicha successor bog‘lanishi',hist='Successor paddonlar va tanlovlar saqlanadi. Oldingi lock owner ustuni bo‘shaydi.',back='Yana confirm yangi davr.',flow='pal_unlock',reverse=True,deny='Receipt yoki topilmadi.')
action('paddon','next','sealed,received>= open,absent>D','Qulfdan keyingi paddon','palseal','Received bo‘lsa ham source locked bo‘lishi kerak.','padsucc','padlockapi padnew padfk','Mavjud yaroqli successor yoki yangisi shu actor-apparatga tanlanadi.','selection',add='mini_paddons va successor birinchi marta',upd='Selection',hist='Source paddon o‘zgarmaydi.',back='Unlock mappingni tozalaydi, paddonni o‘chirmaydi.',flow='pal_next',deny='Locked source shart.')
action('paddon','delete','open>absent absent,sealed,received>D','Ishlatilmagan paketni o‘chirish','pallet','Untouched va FK to‘smasligi kerak.','paddel','paddel padselect padfk padcrud','Jismoniy DELETE, selection FK NULL.','selection',delete='mini_paddons',hist='Sequence qaytmaydi.',back='Yangi create yangi code.',flow='pal_delete',reverse=True,deny='Qulflangan, qabul qilingan yoki yo‘q.')
action('paddon','receive','open,sealed>received received>= absent>D','Paddonni omborga olish','warehouse','Birinchi receipt barcha itemga, replay faqat ayni warehouse va IDlar.','padreceip','padrcv padrcvdb padwh padledger','Birinchi safar barcha stocklar, receipt va ledger bitta tx. Retry mavjud receiptni qaytaradi, tokenni qaytadan tekshirmaydi.','wip stock selection membership',add='stock, inventory movement va receipt_lines birinchi marta',upd='location, receipt_json, barcha WIP processed',hist='Receipt vazn va tarkibi saqlanadi.',side='Warehouse notification',flow='pal_receive',deny='Mavjud code shart.',replay='Oldingi receipt yo‘lida ombor va tartiblangan ro‘yxat tengligi yetadi.')
ent('membership','Rulonning paddonga biriktirilishi','batch_id, har bir qo‘shishda mini_paddon_items.id','paddon_id + progress_batch_id, removed_at','Bir batch bitta faol paketda turadi. Scope apparatining IDsi batch producerini o‘zgartirmaydi.','padold padadd padmove padx','Bo‘sh → assigned → removed. Ko‘chishda avvalgi qator qoladi, yangi qator faol.','paddon wip output selection')
sts('membership',"""free Hali a’zolik yo‘q.|padadd|absence
assigned removed_at IS NULL bo‘lgan bitta qator.|padold padadd|derived
removed Avvalgi membership bor, ammo active qator yo‘q.|padremove|derived""")
facet('membership','sealed','assigned','Paddonda locked_at yoki receipt_json bor','Ko‘chirish yoki olib tashlash rad.','padmove padbase padx','preject plock')
action('membership','add','free,removed,assigned>assigned','Biriktirish va qayta qo‘shish','pallet','Assigned bo‘lsa ayni targetga replay, boshqa targetga free movement va oddiy roll kerak.','padtouch padbatch','padadd padmove padcrud','Ayni targetga takror qator qo‘shilmaydi. Yangi target bo‘lsa eski faol qator yopiladi.','paddon wip',add='Yangi targetga item',upd='Oldingi item va yangilangan paketlar',hist='Added/removed actor va vaqt. QR o‘zgarmaydi.',back='Faqat ochiq paketda remove.',flow='pal_add')
action('membership','output','free>assigned','Yangi rezka natijasini paketlash','queue','Tanlangan yoki explicit yaroqli paket mavjud. To‘liq peremotka, tanlovsiz yoki peremotka paketda bu bog‘lanish yaratilmaydi.','queue_cas padselect','padout padactive qtx','Output bilan bir tranzaksiyada biriktiradi.','paddon selection output wip',add='paddon-output event/batch membership',upd='Paddon timestamp',hist='Qaysi ijrochi qo‘shgani.',back='Yaroqli remove.',flow='queue',other='-')
action('membership','remove','assigned>removed free,removed>D','Bitta yoki guruhni olib tashlash','pallet','Ochiq paddon va har ID mavjud.','padtouch','padremove padcrud padbase','Soft remove.','paddon wip',upd='removed_at va actor',hist='Oldingi item qoladi.',back='Add yangi qator beradi.',flow='pal_remove',reverse=True,deny='Ayni faol membership topilmadi.')
action('membership','transfer','assigned>= free,removed>D','Nomlangan manbadan ko‘chirish','paltransfer','Joriy paket aynan berilgan source.','padx','padx padtransfer padmove','Boshqa paddon_id ga yangi qator.','paddon wip',add='Target item',upd='Eski item va timestamps',hist='Producer, QR va oldingi a’zolik saqlanadi.',back='Teskari yo‘nalish yangi transfer.',flow='pal_transfer',deny='Source item mavjud bo‘lishi shart.')
ent('selection','Faol rezka paddoni tanlovi','actor_role × actor_ref × apparatus_id','mini_active_rezka_paddons.paddon_code va ACTIVE_OUTPUT_PADDON','Bir foydalanuvchi qurilmalarida umumiy. Saqlangan kod va amalda ko‘rinayotgan tanlov farqlanishi mumkin.','padmain padactive padselect','Code tanlash, almashtirish yoki bo‘shatish. Qulf va delete tozalaydi. Sharing, receipt va peremotka projectionni yashiradi.','paddon membership output')
sts('selection',"""unset Qator yo‘q yoki code NULL.|padactive padselect|absence
selected Code bor va load/load_for_output uni qaytaradi.|padactive|derived
filtered Code saqlangan, lekin join yoki status, visibility, kind filtri o‘tkazmaydi.|padactive padrcvdb|derived""")
action('selection','set','*>selected','Active paddon PUT','pallet','Ayni Cut va ko‘rinadigan code.','padselect','padmain padactive padapi','UPSERT actor scope bilan.','paddon',upd='Tanlov va vaqt',side='Shared snapshot invalidatsiya qilinmaydi.',back='Bo‘sh code yoki oldingi yaroqli code.',flow='pal_active')
action('selection','clear','*>unset','PUT bo‘sh code','pallet','Actor va Cut scope.','queue_scope','padapi padmain padactive','Preference NULL.','paddon',upd='Actor selection',flow='pal_active',reverse=True)
action('selection','confirm','selected,filtered>unset','Aynan shu paddon yopildi','palseal','Code mos.','padprint','padlock padlockapi','Barcha actorlarda code=NULL.','paddon',upd='Har bir mos tanlov',back='Unlock avtomatik tanlamaydi.',flow='pal_confirm',other='-')
action('selection','delete','selected,filtered>unset','Unused paddon o‘chirildi','pallet','FK mos.','paddel','paddel padselect','ON DELETE SET NULL.','paddon',upd='Code',flow='pal_delete',other='-')
action('selection','next','*>selected','Keyingi paketni tanlash','palseal','Oldingi paddon tasdiqlangan, yaroqli successor.','padsucc','padnew padactive padlockapi','Scope bo‘yicha successor code yoziladi.','paddon',upd='Selection',hist='Successor mapping',flow='pal_next')
action('selection','filter','selected>filtered','Sharing bekor yoki qabul, peremotka qo‘shildi','derived','Tanlov qatoriga tegilmagan va qo‘shimcha eligibility sharti bajarilmaydi.','padselect','padactive padset padadd padrcvdb','GET va output o‘qishida NULL.','output paddon',side='Tanlovsiz natija bo‘lishi mumkin.',flow='pal_settings pal_receive pal_add',other='-')
action('selection','visible','filtered>selected','Ruxsat qaytdi yoki oxirgi peremotka yechildi','derived','Aynan o‘sha code hali bor va barcha filterlardan o‘tdi.','padselect','padactive padset padremove','Amaldagi join code qaytaradi.','paddon',flow='pal_settings pal_remove',other='-',reverse=True)
ent('paddon_policy','Paddon ko‘rinishi va ko‘chirish sozlamasi','global singleton','mini_paddon_management_settings','Ikki mustaqil flag. Visibility ko‘rishni, free movement ko‘chish va unlock doirasini boshqaradi.','padsetting1 padsetting2 padset padsetapi','Ikkalasi default false. PUT faqat berilgan qiymatlarni o‘zgartiradi.','selection paddon membership')
sts('paddon_policy',"""restricted worker_visibility_enabled=false, free_movement_enabled=false.
visible worker_visibility_enabled=true, free_movement_enabled=false.
movable worker_visibility_enabled=false, free_movement_enabled=true.
both worker_visibility_enabled=true, free_movement_enabled=true.""",'padsetting1 padsetting2 padset','flags')
for a,m,flag in [('share','restricted>visible movable>both visible,both>=','worker_visibility_enabled=true'),('hide','visible>restricted both>movable restricted,movable>=','worker_visibility_enabled=false'),('allow','restricted>movable visible>both movable,both>=','free_movement_enabled=true'),('restrict','movable>restricted both>visible restricted,visible>=','free_movement_enabled=false'),('enable_both','*>both','ikkala qiymat true'),('disable_both','*>restricted','ikkala qiymat false'),('share_only','*>visible','visibility=true, free=false'),('move_only','*>movable','visibility=false, free=true')]:
    action('paddon_policy',a,m,'Settings PUT '+flag,'palset','Kamida bitta flag aniq. Berilmagan qiymat turadi.','','padmain padsetapi padset','Singleton update, actor va vaqt.','selection paddon membership',upd='Settings, updated_by',hist='Oxirgi actor',side='Live xabari.',back='Yangi PUT. Oldingi membershiplar o‘zidan qaytmaydi.',flow='pal_settings',reverse=a in ('hide','restrict','disable_both'))
action('stock','pallet','absent>available available>=','Paddon umumiy kirimi','warehouse','Har bir member uchun, existing faqat replay.','padreceip','padrcv padrcvdb padledger','Stocklar va ledger barcha rulonlarga birgalikda. Retry qayta yozmaydi.','wip paddon',add='Stock, movement, line birinchi marta',hist='Producer va QR, warehouse, actor.',flow='pal_receive')
action('wip','pallet','waiting>processed in_use,processed,peremotka,absent>D','Paddon yangi qabul','warehouse','Ayni batch receiptga birinchi kiradi.','padreceip','padrcv padrcvdb fgrule','Warehouse marker.','paddon stock',add='Inventory va stock',upd='WIP va receipt',hist='Receipt line per QR',flow='pal_receive',deny='Har bir a’zo waiting va final bo‘lishi kerak.')
cover('paddon.absent.create',vx='palunlock pdelete',a='padsplit')
cover('paddon.open.add membership.free.add',vx='paddback preceipt pweight',ng='pdeny preject',a='padmulti')
cover('paddon.sealed.add',n='pmove plock')
cover('paddon.received.add',n='preceipt')
cover('paddon.open.remove membership.assigned.remove',vrh='paddback pweight',a='padmulti')
cover('paddon.open.transfer membership.assigned.transfer',vxh='pxfer',nga='padmulti',ng='pxfer')
cover('paddon.sealed.transfer',ng='pxfer')
cover('paddon.open.print',vag='padprintcut')
cover('paddon.received.print',va='padprint')
cover('paddon.absent.print',na='padprintcode')
cover('paddon.open.confirm',vx='plock palunlock punlock')
cover('paddon.sealed.confirm',vdh='plock punlock')
cover('paddon.sealed.unlock',vrh='palunlock punlock',nag='padunlock',ng='punlock palunlock')
cover('paddon.open.unlock',vrd='punlock')
cover('paddon.received.unlock',n='punlock')
cover('paddon.sealed.next',vdx='plock punlock')
cover('paddon.open.delete',vrx='pdelete',ng='pdelete paddelete')
cover('paddon.received.delete',ng='pdelete')
cover('paddon.open.receive wip.waiting.pallet stock.absent.pallet',vxh='preceipt pcross',ng='preceipt',na='padwa padwb')
cover('paddon.received.receive stock.available.pallet',vdh='preceipt',ng='preceipt')
cover('membership.assigned.add',vdh='pmove')
cover('membership.removed.add',vrh='paddback')
cover('membership.free.output',vx='poutput pselect plock')
cover('selection.unset.set selection.selected.set',vsx='padpref padshared padprefscope',n='padprefbad')
cover('selection.selected.clear selection.unset.clear',vrds='padpref')
cover('selection.selected.confirm',vx='plock')
cover('selection.unset.next',vx='plock')
cover('selection.selected.delete',vrx='pdelete')
cover('paddon_policy.restricted.enable_both',v='palbrig',ng='palbrig')
cover('paddon_policy.restricted.allow paddon_policy.movable.restrict',vag='padmanaged')
cover('paddon_policy.movable.share paddon_policy.both.hide',vax='padvisible')
pair('palunlock','paddon.absent.create paddon.open.confirm paddon.sealed.unlock')
pair('punlock','paddon.open.add paddon.open.confirm paddon.sealed.confirm paddon.sealed.next paddon.sealed.unlock paddon.open.unlock paddon.open.confirm paddon.sealed.next')
pair('preceipt','paddon.open.receive paddon.received.receive')
pair('padpref','selection.unset.set selection.selected.set selection.selected.set selection.selected.clear selection.unset.clear')
pair('padvisible','paddon_policy.restricted.allow paddon_policy.movable.share paddon_policy.both.hide')
pair('padmanaged','paddon_policy.restricted.allow paddon_policy.movable.restrict')
pair('paddback','membership.assigned.remove membership.removed.add')
inv('member','Bitta QR batch uchun ko‘pi bilan bitta faol a’zolik. Qulflangan yoki qabul qilingan paket tarkibi oddiy edit bilan o‘zgarmaydi.','membership paddon wip','membership.*.add membership.*.output membership.*.transfer membership.*.remove paddon.*.confirm paddon.*.receive','Partial unique index, ordered locks, received va lock tekshiruvlari.','Ombor direct endpointi alohida yo‘l, ma’lumot resetini oddiy edit bilan aralashtirmaslik kerak.','padold padmove padx padout padbase','pmove plone plock preject poutput','Bir batchni ikki output target, transfer va receipt bilan bir vaqtda tekshirish.')
inv('weight','Brutto alohida saqlangan yoki o‘lchangan kgdan. Tara sotilsa netto brutto bilan teng, aks holda brutto minus bobina. Noma’lum komponent tegishli summani noma’lum qiladi.','paddon membership output frame','output.*.correct frame.*.measure membership.*.remove membership.*.add membership.*.transfer paddon.*.receive','Noyob batchlar va olti xonali birlik, checked_add/sub. Paddonning o‘z vazni kirmaydi. Receipt hisobida saqlangan qiymatlar.','Gross 0 yoki yo‘qligi, metadata-only correction, tarixiy tara, overflow.','padweight padwdb padtypes padbase outcorr','pgross ptare ptarecorr psold ppartial pzero pdecimal pinvalid paudit pgrossfix pmicro premoved pover pweight','Tahrir → transfer → receipt bilan birga UI va PG aniqligi.')
for token in ('frame.pending.measure','output.absent.record','output.completed.correct','frame.measured.correct'):
    for row in findrows(token):row['guards']+=gs('padnet')
rev('unlock','Print confirm lock qo‘yadi va barcha active selectionni bo‘shatadi.','Qulf ochiladi, can_manage_items yana hisoblanadi.','Hisobot, itemlar va yaratilgan successorlar saqlanadi. Oldingi selection tiklanmaydi, source mapping o‘chadi.','Receipt ochishga yo‘l bermaydi.','Ochiq bo‘lsa no-op, keyingi confirm yangi davr.','padlock padnew padlockapi','punlock palunlock')
rev('member','Add, transfer yoki avtomatik output yangi membership yaratadi.','Remove soft belgi beradi. Teskari transfer mos targetga yangi a’zolik ochadi.','Avvalgi actor, sana va batchning produceri.','Qulflangan yoki qabul qilingan paket rad. Yopishdan oldin ham transfer uchun eligible batch kerak.','Ayni targetga takror add oddiy yo‘lda skip. Eski source bilan takror transfer rad.','padmove padremove padx padadd','pmove paddback pxfer')
scenario('seal','Confirm → successor → unlock → confirm → yangi successor','paddon.open.confirm paddon.sealed.next paddon.sealed.unlock paddon.open.confirm paddon.sealed.next','Unlockdan keyin oldingi successor mapping ishlatilmaydi.','Birinchi successor va uning tanlovi o‘chirmasdan saqlanadi.','Yangi confirmation shu actor uchun boshqa code beradi.','padnew padlock padfk','punlock','Test o‘rtada takror confirm va unlock ham qiladi.',True,True)
scenario('receive','Paddonga QR → ombor → retry','paddon.open.add paddon.open.receive paddon.received.receive','Barcha a’zolar eligible. Bir xil warehouse va IDlar retry uchun yetarli.','Stock va ledger takrorlanmaydi.','Oddiy add, unlock va transfer bloklanadi.','padrcv padrcvdb padbase','preceipt',loop=True,boundary=True)
link('paddon','selection','Confirm','Barcha foydalanuvchilarning shu koddagi tanlovini olib tashlaydi.','padlock padactive','plock')
link('membership','wip','Transfer','Paddon workspace o‘zgaradi, hisobning producer va QRsi o‘zgarmaydi.','padx padtypes','pcross paddback')
link('selection','output','Use active','Tx tanlovni qayta oladi. Tanlovsiz ham QR, peremotka avtomatik qo‘shilmaydi.','padout padactive','plock padpg')
link('paddon','stock','Receive','Har bir batch uchun stock, movement va receipt line.','padrcvdb padledger','preceipt pcross')
finding('successor','P2','Bo‘sh successor uchun DELETE old tekshiruvi FKni qamramaydi','Confirm → yangi successor → undan hali foydalanmasdan DELETE.','create_active_paddon_successor bilan alohida FK qatori bor. Delete lock, updated_at, items, receipt va inventory tekshiradi. Successor FKda ON DELETE SET NULL yo‘q.','Qaysi holatda bo‘sh davomchini o‘chirish mumkinligi UNKNOWN.','Qulf yechilmaguncha FK sabab StoreFailed ehtimoli. Real servisda qayta ishlab ko‘rilmadi.','padnew padfk paddel padlock padselect','pdelete punlock','IMPLEMENTED',True)
anomaly('successor','guard_conflict','Successor faol tanlovda, lekin hali item yo‘q.','Source mapping FKsi mavjud ekan, selection FKni tozalashning o‘zi deletega yetmaydi.','Source unlock yaroqli bo‘lsa mapping o‘chadi. Avvalgi source received bo‘lsa bu yo‘l ham yopiq.','padnew padfk padlock paddel','punlock')
anomaly('peremotka_package','apparent_terminal','Peremotka paddonini Werka qabul qilmaydi.','Alohida bir xil turdagi paddonga qo‘shish mumkin, explicit transfer va active tanlov cheklangan.','Paddon ochiq bo‘lsa remove mumkin. QRning keyingi biznes holati noma’lum.','padadd padx padrcv padactive wflow','','UNKNOWN')
spec('succ','Yopilgan source va yangi bo‘sh successor, membership yo‘q.','Avval successor delete, source unlockdan keyin delete. Received source bilan alohida.','FK mavjudligida ziddiyatni qayd qilish, tanlov va ID yo‘qolmasin. Mapping o‘chgan va barcha guardlar mos holatni alohida sinash.','paddon.sealed.next paddon.open.delete paddon.sealed.unlock','padnew padfk paddel padlock')
spec('peremotka','Bir peremotka, bir oddiy batch va ochiq bo‘sh paddon.','Ikkisini bir requestda qo‘shish, peremotkani alohida biriktirish, active tanlash, transfer va receipt.','Aralash qo‘shish butunlay rad. Biriktirilgan peremotka ordinary output selection va tayyor qabuldan tashqarida. QR va sabab saqlanadi.','membership.free.add membership.assigned.transfer selection.unset.set wip.peremotka.pallet','padmove padadd padactive padx padrcv')
spec('palcompete','Waiting QR aktiv a’zo. Ikki ruxsatli actor.','Bir vaqtning o‘zida boshqa paddonga transfer, eski paddon confirm va ombor receive.','Hech bir holatda ikki active membership yoki yarim receipt yo‘q. Sealed va receiveddan keyin transfer rad.','membership.assigned.transfer paddon.open.confirm paddon.open.receive','padx padlock padrcvdb')
