ref('pre','c:print_preflight','PrintPreflightStatus','is_live_at','begin_print_preflight','advance_print_preflight_at_revision','validate_print_preflight_start')
ref('predb','p:print_preflight','put_with_event','update_with_event_checked','consume_print_preflight_hold_tx','cancel_print_preflight_hold_tx','persist_queue_status')
ref('pred','g:120',(1,28))
ref('prev','g:157',1)
ref('prhttp','h:print_preflight','production_map_print_preflight',(46,100))
ref('qcontrol','q:service_parts/snapshot_order_action_control',(33,95),(378,467))
group('c:tests/print_preflight',"""preedit 20 Rang sinovida layout edit haqiqiy Startgacha.
prere 62 Passed → reopen → failed, ID va ketma-ketlik qoladi, retry.
preold 107 Startdan keyin rangni qayta ochib bo‘lmaydi.
prefr 138 Passed dan freeze bo‘lganda ish boshlanmaydi.
preretry 280 Bitta natijani tasdiqlash, boshqa scope rad.
prebusy 313 Boshqa order holdi Start bloklaydi.
prerun 386 Rang tugmasi, muddatsiz running, failed, yangi sinov, passed va haqiqiy Start.""",'memory')
guards['GUARD-QUEUE-TOOLS']['rule']='Pechatda faol hold bo‘lsa aynan passed hold ID shart. Faol hold ham, ID ham bo‘lmasa validate_print_preflight_start o‘tkazadi. Qolip talabida validatsiya, avtomatik tasdiq yoki qayta checkout. Material siyosati va scan alohida.'
guards['GUARD-QUEUE-TOOLS']['evidence']+=ev('pre predb')
role('print','Bosma operatori yoki admin workspace','AdminAccess | ProductionMapManage | ApparatusQueueManage','Actor so‘nggi o‘zgarishda yangilanadi. Holdni ochgan shaxsga tenglik guard emas.','Pechat va admin workspace yoki assigned apparat','Sinov WIP claim yoki sarf emas.','prhttp pre')
ent('preflight','Bosma rang sinovi','hold_id, idempotency_key','mini_print_preflight_holds.status, revision, previous_queue_state, expires_at_unix','held, running va passed apparatni band qiladi. expires_at_unix eskirgan clientlar uchun qolgan, TTL yo‘q. Haqiqiy Start alohida.','pre predb pred prev','Yangi hold running bo‘ladi. Failed yoki cancel navbatni qaytaradi. Passed qayta sinov yoki haqiqiy Startga olib boradi.','queue machine session order control')
sts('preflight',"""none Bu ID yo‘q.|pre|absence
held Qabul qilinadi, hozirgi begin birdan running yozadi. Kirish writeri eski yoki noma’lum.|pre pred|stored|IMPLEMENTED|writer_unknown
running Sinov davomida joy band. Production run tuzilmagan.
passed Rang tasdiqlangan, navbat hali print_preflight.
failed Natija mos emas, slot bo‘shaydi.|pre predb|stored|IMPLEMENTED|row
cancelled Sinov yoki freeze orqali bekor qilingan.|pre predb|stored|IMPLEMENTED|row
consumed Haqiqiy Startda hold ishlatilgan.|predb qtx|stored|IMPLEMENTED|row""",'pre pred')
guard('pre_begin','Active control, order pechatga mos. ID va idempotency_key 1–200 bayt. print_preflight_allowed = bosma + actionable pending va requeued emas. Boshqa aktiv order yoki hold bo‘lmasin.','pre qcontrol predb pred','PrintPreflightActive / QueueActionNotAllowed','prerun prebusy')
guard('pre_rev','Order, uskuna va ID bir xil. Mutatsiya revision teng, eski clientda faqat 0 va reopen emas. Retry ayni natijada revision joriy yoki undan bir kam, yoxud yuborilmagan. Active control va live status haqiqiy o‘zgarishga kerak.','pre predb prev','PrintPreflightNotReady / PrintPreflightActionNotAllowed','prere preold preretry')
guard('pre_reopen','Lock ostida shu stage da passed, queue print_preflight, global active. Start boshlab yuborilgan yoki eskirgan hold rad.','pre predb','PrintPreflightNotReady','prere preold')
for a,m,trigger,g,rule,after in [
('hold','none>running held>running','hold','pre_begin','Yangi sinov yoki oldingi held ni davom ettirish. Bir xil orderning live holdi qaytishi mumkin.','Queue print_preflight. Yangi hold revision 0.'),
('start','held>running','start','pre_rev','Eski held. Runningda retry.','Queue o‘zgarishsiz.'),
('pass','running>passed','passed','pre_rev','Running sinov natijasi.','Joy band, endi haqiqiy Start mumkin.'),
('reopen','passed>running','reopen','pre_rev pre_reopen','Avvalgi qarorni qayta ko‘rish.','Navbat joyi va hold ID saqlanadi.'),
('fail','held,running>failed','failed','pre_rev','Hali natija tasdiqlanmagan.','Oldingi pending tiklanadi yoki yo‘q qator qayta o‘chadi.'),
('cancel','held,running>cancelled','cancel','pre_rev','Passedni bevosita cancel qilib bo‘lmaydi.','Oldingi queue tiklanadi.'),
('consume','passed>consumed','queue-action Start','queue_tools queue_scope','Asosiy ish shartlari ham bajariladi.','Queue in_progress va run yaratiladi.'),
('freeze','held,running,passed>cancelled','Freeze tarkibida','ctrl_target','Passed direct stop yoki running ish uchun so‘ralgan stop.','Navbat frozen. Bu alohida hold cancel API emas.')]:
    action('preflight',a,m,trigger,'print' if a not in ['consume','freeze'] else 'queue' if a=='consume' else 'mgr',rule,g,'pre pred predb qtx qcontrol prhttp ctrfreeze ctrlintent',after,'machine queue session control',add='Yangi hold va live hodisa' if a=='hold' else 'Start hodisalari' if a=='consume' else 'Live o‘zgarish',upd='Hold, o‘zgarishda revision va actor, kerakli queue state',delete='Oldingi state bo‘lmasa queue qatori' if a in ['cancel','fail'] else '',hist='created_at va oldingi queue qiymati saqlanadi.',side='Navbat va eligibility qayta o‘qiladi.',flow='queue' if a=='consume' else 'control queue' if a=='freeze' else 'preflight',back='Passed bo‘lsa reopen. Failed yoki cancelled dan yangi hold kerak. Consumed ni qayta ochib bo‘lmaydi.',other='D' if a!='hold' else '-',deny='Shu ID holatidan yangi o‘zgarish uchun ruxsat yo‘q. Ayni javob takrori alohida.',reverse=a in ['cancel','reopen'],replay='Ayni hold/key yoki mos decision retry statusni qaytaradi. Eski o‘zgarishni keyingi siklga qo‘llamaydi.')
action('queue','trial','pending>print_preflight','Rang sinovini boshlash','print','Ishni boshlamasdan apparat slotini oladi.','pre_begin','pre predb qcontrol','Oldingi state holdga yoziladi.','machine preflight',add='Muddatsiz running hold',upd='mini_queue_states',side='Boshqa order Start ololmaydi.',back='Failed yoki cancel.',flow='preflight',other='D',deny='Faqat pending va actionable ish yangi hold oladi.')
action('queue','end_trial','print_preflight>pending','failed yoki cancel','print','Sinov held yoki running.','pre_rev','pre predb','Avvalgi pending tiklanadi. Qator bo‘lmagan bo‘lsa implicit pending.','preflight machine',upd='Hold va queue',delete='Avval qator bo‘lmasa print_preflight qatori',hist='Hold statusi qoladi.',flow='preflight',other='-',reverse=True,back='Yangi hold.')
cover('preflight.none.hold queue.pending.trial',vsx='prerun prere preold',ng='prebusy')
cover('preflight.running.pass',vsxd='preretry prere',g='prerun')
cover('preflight.passed.reopen',vrsxhd='prere',ng='preold')
cover('preflight.consumed.reopen',n='preold')
cover('preflight.running.fail queue.print_preflight.end_trial',vsx='prerun prere',d='preretry')
cover('preflight.running.cancel',vrd='preretry')
cover('preflight.passed.consume',vsx='preold prerun')
cover('preflight.passed.freeze queue.print_preflight.admin_freeze',vsx='prefr')
cover('queue.print_preflight.start',vsx='preold prerun')
pair('prere','preflight.none.hold preflight.running.pass preflight.passed.reopen preflight.running.fail')
pair('prerun','preflight.none.hold preflight.running.fail')
pair('prerun preold','preflight.none.hold preflight.running.pass preflight.passed.consume')
pair('prerun','queue.pending.trial queue.print_preflight.end_trial queue.pending.trial queue.print_preflight.start')
pair('preold','preflight.passed.consume preflight.consumed.reopen')
pair('prefr','preflight.running.pass preflight.passed.freeze')

inv('print','Kanonik bosma apparat uchun faqat bitta live hold. Passed hali ish boshlanganini anglatmaydi.','preflight machine queue session','preflight.*.hold preflight.*.consume preflight.*.reopen queue.*.start','Partial unique index, revision compare va asosiy Start transaction.','Oldingi qarorni yangi siklga qo‘llash, boshqa orderdan claim, stale control.','pre pred predb qtx','preold prere prerun prebusy','Ikkita xizmatdan parallel rangni qayta ochish va Start.')
link('preflight','machine','hold, passed, failed','Running va passed apparat slotini saqlaydi. Failed bo‘shatadi.','pre predb','prerun')
link('preflight','queue','hold consume','Oldingi pending yoki yo‘q qator sinov bilan print_preflight. Start bilan in_progress.','pre predb qtx','prerun')
rev('colour','Passed rangni tasdiqlaydi va slotni ushlab turadi.','Revision mos bo‘lsa ayni hold running.','Yaratilgan vaqt, ID, oldingi queue holati va ketma-ketlik.','Consumed dan, frozen hold yoki stale revision bilan rad.','Mos oldingi revisionda ayni holat qaytishi mumkin. Yangi davrni eskisi almashtirmaydi.','pre predb','prere preold preretry')
scenario('colour','Hold → passed → reopen → failed','preflight.none.hold preflight.running.pass preflight.passed.reopen preflight.running.fail','Har qadamda mos revision. Failed slotni bo‘shatadi.','Yagona hold ID va avvalgi queue.','Yangi sinov yangi ID bilan.','pre predb','prere','',True,True)
anomaly('held','writer_unknown','held enum va constraintda bor.','begin yangidan running qo‘yadi. Eski heldga start yo‘li saqlangan.','Legacy mavjudligi noma’lum. Unreachable soniga qo‘shilmagan.','pre pred','','UNKNOWN')
spec('colour','Passed hold va bitta revision.','Ikki xizmatda bir vaqtda Start va reopen.','Faqat bitta natija. Consumed bo‘lsa active run va in_progress. Running bo‘lsa hali queue print_preflight va yangi run yo‘q.','preflight.passed.consume preflight.passed.reopen','pre predb qtx')
