ref('jnsource','d:production_journal.sql',(1,24),(25,60),(66,80))
ref('jncut','d:production_journal.sql',(81,110),(111,136),140)
ref('jnpg','d:production_journal','production_journal_orders',79,'production_journal_batches','production_journal_rolls','production_journal_order','production_journal_batch')
ref('jnapi','a:preparation/production_journal','production_orders','production_batches','production_rolls','production_order','production_batch','update_production_note','update_output_notes')
ref('jnscan','a:preparation/production_journal','scanned_roll_notes',184,196,'has_rezka_assignment','roll_scan_capabilities')
ref('jnreq','l:preparation','PreparationNoteViewerRole','for_principal','PreparationNoteAudience','PreparationOutputNoteUpdate','changes',(149,163),(176,188))
ref('jnorder','d:production_notes','update_production_order_note',23,41,50,'production_notes_for_receipts')
ref('jnout','d:output_notes','update_output_notes',48,71,94,111,'lock_output_note_owner')
ref('jnread','d:output_notes','output_notes_for_barcode','output_notes_for_inventory_groups',263)
ref('jnstock','d:output_notes','update_inventory_roll_notes',153,180,203)
ref('jnmover','a:preparation/paddons','paddon_actor','inventory_material_actor','inventory_material_scope','save_inventory_roll_notes')
ref('jnddl','g:198',1)
ref('jntarget','g:199',1)
ref('jnaud','g:203',1)
ref('jnsync','a:preparation/production_journal_sync','JournalView','valid_status','fingerprint','with_checkpoint','read_window','sync_frame','sync_production_journal',199)
ref('jnspec','t:preparation_production_journal','check_production_notes','check_output_workspace','check_note_audiences')
ref('jnstocktests','t:raw_material_paddons',860,872)
tst('jnpg','t:preparation_production_journal',21,'PG confirmed, dedup, roll scope va ikkala note, revision race va audience.','postgres')
httptests('preparation',"""jnscan 4 Rezka scan ruxsati note edit bermaydi.
jnscope 34 Reprint va note ko‘rinishi.
jnpage 224 Master capability, paging.
jnvalidate 608 Production note master, payload.""")
role('note_mover','Material ta’minotchi','GscaleCatalogRead va InventoryMovementManage','Actorning warehouse va item group scope. Note owner asl receipt actor_ref.','Physical placement ayni omborda.','Ready roll, available yoki on_paddon va qty >0 kg.','jnmover jnstock prepavail')
role('note_scan','Rezka master, Homashyo rezkachi, rezka apparatchi','Role ga mos capabilities ro‘yxatidan kamida biri.','Audience bo‘yicha alohida batch va roll tekshiriladi.','Aparatchi assignmenti faol rezka ID bilan mos bo‘lsa viewer=rezka_worker.','Barcode orqali receipt.','jnscan jnread jnreq')
guard('jnorder','Tayyorlov masterining journal_orders ro‘yxatida order. NULsiz ID ≤512, trim matn ≤2000, expected_revision≥0. Order advisory lockdan keyin aynan mos, checked_add.','jnreq jnorder jnapi','Not found, Invalid yoki Conflict.','jnpg jnvalidate')
guard('jnout','Bitta yoki 1..100 turli batch:ID yoki 1..100 receipt_name. ID ≤1024, rev 0..9007199254740990, barcha target ownerda, expected mos. Text yoki audience kamida biri, trim 2000.','jnreq jnout jnapi','Bir target xato → butun guruh rollback.','jnpg')
guard('jnstock','Supplier warehouse va group, positive available yoki on_paddon, prepared receipt, physical joy mos. Ayni revision, audience NULL, material_taminotchi rolini olgan yoki owner_ref o‘zi.','jnmover jnstock prepavail','Forbidden yoki Conflict.','xp')
guard('jnscan','QR trimmed 1..1024. Principal viewer va capability. Faqat uchta rezka viewer uchun store lookup. Audience NULL yoki rol mos.','jnscan jnread jnreq','Ruxsat bo‘lmasa Forbidden. Boshqa ruxsatli viewer uchun ikkala note null.','jnscan jnscope jnpg')
guard('jnvisible','Order viewda order ID bor. Batch master owner_key, role va ref mos. Receipt submitted va payload.actor_role=tayyorlov_masteri, actor_ref mos. Cut rejasida submitted_by mos.','jnsource jncut jnpg','Filtrlangan yoki yo‘q.','jnpg')
guard('jnsync','1..10000 qator, q ≤200. Paddon uchun all/available/empty. Orders, batches, rolls uchun all/active/completed. Hashlar 22 URL-safe ASCII, soni lengthdan katta emas.','jnsync jnpg','Invalid. Watch ko‘pi 7s.')
ent('journal','Tayyorlov ishlab chiqarish jurnali','master_ref × order_id. Batch va roll ko‘rinishlari alohida','production_journal.sql CTE. Queue progress eventlaridan mustaqil','Order statusiga tenglashtirilmaydi. active_batch_count RPS va cut proyeksiyalaridan. RPS current va history DISTINCT ON bilan ajratiladi.','jnsource jncut jnpg jnapi','Orderli batch yoki cut → active. Faqat yopiq yoki alohida kirim → completed. Yangi faol batch uni yana active ko‘rsatadi.','order cutting cut_control rps receipt split order_note output_note journal_sync session')
sts('journal',"""none Owner/order uchun journal_batches yo‘q.
active Kamida bitta active batch. Roll soni 0 bo‘lishi mumkin.
completed Kamida bitta batch va active_batch_count=0.""",kind='derived')
facet('journal','cancelled','active','Cut status pending va control_state cancelled, shu master topshirgan.','SQL c.status<>completed bilan active hisoblaydi. Worker queue cancelledni filtrlaydi.','cutcontrol cutread jncut jnpg','cutjob')
facet('journal','implicit','active completed','Batch link yo‘q yoki batch_order_id va original order mos emas.','Order kesimida receipt:EPC yopiq synthetic batch. Global batch ko‘rinishi farq qiladi.','jnsource jncut','jnpg')
facet('journal','cut','active completed','cut:{job_id}:{order_id} synthetic batch.','Direct order roll va ikkigacha committed guided split natijasi. Receipt va cut bir orderda ikkilantirilmasligi uchun direct synthetic chiqariladi.','jncut jnpg')
action('journal','begin','*>active','Yangi orderli RPS yoki bichim','derived','Joriy masterga tegishli active batch yoki pending job.','jnvisible','jnsource jncut jnpg cutplan rps','CTE qayta o‘qiladi, alohida status UPDATE yo‘q.','rps cutting',journal='Active count +1, roll nol bo‘lishi mumkin.',side='Order ro‘yxat filtri.',back='Barcha batchni tugatish.',flow='journal')
action('journal','receipt','none>completed active,completed>=','Kirim tasdiqlanadi','derived','Oldin active batch bo‘lmasa standalone orderli receipt yoki yopiq tarix.','jnvisible','jnsource jnpg jncut cutgscale rawrcptstock','Receipt/EPCni earliest receipt_posted bilan join.','receipt rps cutting',journal='Net kg uchun event → batch print → receipt. Formula event → receipt snapshot. Gross batchdan.',hist='Provenance qayta assignmentga bog‘liq emas.',side='Roll, order va batch hisoblari qayta hisoblanadi.',flow='journal')
action('journal','stop','active>completed:last active>=:remaining none,completed>-','Batch stop yoki ish tugashi','derived','last yagona active. remaining boshqa faol batch bor.','jnvisible','jnsource jncut jnpg cutwork rps','Current batch historydan oldin o‘qiladi. Cut completed_at.','rps cutting',journal='Yakun va active count.',back='Yangi batch orderni yana active qiladi.',flow='journal')
action('journal','cancel_cut','active>= none,completed>-','Pending bichim cancel','prep','Master pendingni cancelled qiladi.','cutmaster','cutread cutcontrol jncut jnpg','Control o‘zgaradi, c.status pending qoladi.','cutting cut_control',upd='cutting_jobs.control_state',hist='master_control event',journal='Jurnal hali ham active hisoblaydi.',side='Navbatdan chiqadi.',flow='cut_control journal',level='CONFLICT')
action('journal','split','active,completed>= none>-','Guided kesish natijasi','derived','Keng rulon order_id bo‘sh. Birinchi split, yoki intermediate.guided_roll bilan ikkinchisi.','jnvisible','jncut jnpg spcommit','Split response_json.outputs order_id orqali cutting jobga moslanadi.','split material cutting',journal='Order kesimida o‘lchangan child kg, uzunlik, parent EPC.',hist='Root receipt saqlanadi.',flow='journal')


finding('journal_cancel','P1','Bekor qilingan bichim jurnalda faol qoladi','Bitta orderda yagona pending job → master Cancel → Orders active va worker queue.','control_state=cancelled, status=pending. read_queue cancelledni filtrlaydi. cutting_plans submitted_by bilan oladi, controlga filtr yo‘q. c.status<>completed rost. active_batch_count>0.','Ikkala proyeksiyaning amaldagi filtri turlicha. Bekor qilingan ish uchun biznes filtri UNKNOWN.','Ishga tushirib bo‘lmaydigan order completed filtriga qaytmasligi mumkin.','cutcontrol cutread jncut jnpg','cutjob')
anomaly('jn_cancel','dead-end projection','Bekor qilingan orderli jobda active_batch_count kamayishi.','CuttingControl cancelled dan chiqish yo‘q. Jurnal hisobida job active bo‘lib qoladi.','Boshqa joblarni yakunlash ham ayni orderdagi ushbu hissaning o‘zini olib tashlamaydi.','jncut jnpg cutcontrol cutwork cutread',level='CONFLICT')
anomaly('jn_master','ownership split','A master job yaratdi. B shu teamni olib keyin worker keng rulon kiritdi.','cutting_plans A bilan, confirmed B bilan olinadi. Bitta owner kontekstida bu juftlik join bo‘lmaydi.','Yangi master nomiga o‘tgan joblar bo‘yicha jamoa tarixi talabi aniqlanmagan.','tswap cutreceipt cutgscale jnsource jncut')
spec('jn_cancel','Shu master va orderda yagona pending cutting.','Cancel, worker queue, journal/orders?status=active va completed, keyin sync.','Joriy SQLda queue bo‘sh, active soni 1. Kutilma egasi tanlagach bekor ishni tarixga qanday chiqarish va hisobni tekshirish.','cut_control.active.cancel journal.active.cancel_cut','cutcontrol cutread jncut jnpg jnsync','P0')
spec('jn_master','Bichim A dan, team hozir B da.','B workeridan ochiq keng roll va split. A va B jurnallarini taqqoslash.','Receipt B da, cut reja A da. Ikkisida ham cutting_outputs orqali shu rollni bog‘lash mumkinligini alohida tekshirish.','cutting.running.detach.park journal.active.split journal.active.receipt','tswap cutreceipt cutgscale jnsource jncut')
question('jn_cancel','Cancel qilingan yoki boshqa masterga o‘tgan bichim qaysi jurnalda va qaysi filtrda turishi kerak?','Faol ishlar soni va reja/fakt bog‘lanishi o‘zgaradi.','jnsource jncut cutcontrol tswap')
ent('order_note','Tayyorlov order eslatmasi','order_id, barcha ko‘rish huquqli masterlar uchun bitta revision','mini_preparation_production_order_notes','Orderning asl kirimga bog‘liq umumiy eslatmasi.','jnorder jnddl jnreq','Yo‘q → yozish → o‘zgartirish yoki bo‘sh matn. Bo‘sh ham yangi revision.','journal receipt')
sts('order_note',"""none Qator yo‘q. Javobda text bo‘sh va revision 0.|jnorder|absence
text revision>0 va note bo‘sh emas.
cleared revision>0 va trim(note) bo‘sh.""")
for a,target,title in [('write','text','Matnni yozish'),('clear','cleared','Matnni bo‘shatish')]:
    action('order_note',a,'*>'+target,title,'prep','Trim natija '+('bo‘sh.' if a=='clear' else 'bo‘sh emas.'),'jnorder','jnorder jnreq jnapi jnddl','Order lock, INSERT ON CONFLICT UPDATE revision +1.','journal receipt',add='Birinchi qator bo‘lmasa',upd='note, revision, updated_by va vaqt',hist='Oxirgi versiya va muallif. SQLda oldingi matn uchun alohida event ko‘rinmadi.',journal='Order va asl kirimga bog‘liq read model.',side='Inventory invalidation.',back='Avvalgi matn bilan yangi revision.',flow='jn_note',reverse=a=='clear',replay='Old expected bilan takror stale.')
ent('output_note','Tayyorlov batch yoki rulon eslatmasi','owner_ref × target_kind × target_id','mini_preparation_output_notes.note, audience_roles, revision','Matn va audience mustaqil. Receipt_name roll kaliti. Haqiqiy RPS uchun batch:ID.','jntarget jnaud jnout jnread jnreq','Target borligi va barcha revisionlar tekshiriladi → matn yoki audience o‘zgaradi → inventory invalidation.','journal raw_unit receipt rps')
sts('output_note',"""none Eslatma qatori yo‘q.|jnout|absence
public audience_roles NULL. O‘quvchi endpointi ruxsatini ham tekshiradi.
roles audience_roles bo‘sh bo‘lmagan ro‘yxat.
private audience_roles = {}. Owner istisnosi bor.""")
facet('output_note','empty','public roles private','note bo‘sh','Revision va audience saqlanishi mumkin. Text yozish audience ni o‘zgartirmaydi.','jnout jnstock jnreq','jnpg')
for a,target,mode in [('all','public','All'),('restrict','roles','Roles ro‘yxati bo‘sh emas'),('private','private','Roles []')]:
    action('output_note',a,'*>'+target,'Audience '+mode,'prep','Audience yuborilgan, text ixtiyoriy.','jnout','jnout jnreq jnapi jnaud','Owner lock va barcha targetga atomik revision +1.','journal receipt rps',add='Yangi qator bo‘lmasa',upd='audience_roles, updated_by_name, updated_at va berilgan matn',hist='Snapshot. Text yuborilmasa mavjud qiymat saqlanadi.',journal='Batch note kelajakdagi shu batch QRlariga ham ta’sir etadi.',side='Inventory invalidation.',back='Avvalgi audience yangi revision bilan.',flow='jn_output')
for a,scope,gs1,desc,f in [('text','prep','jnout','Audience yuborilmaydi. Bo‘sh matn mumkin.','jn_output'),('stock','note_mover','jnstock','Faqat roll. asset_ref→receipt_name. Bo‘sh matn mumkin.','jn_stock')]:
    action('output_note',a,'none>public public,roles,private>=','Note matni',''+scope,desc,gs1,'jnout jnstock jnapi jnmover jnreq','Owner lock va revision +1.','journal receipt material',add='Yangi qator bo‘lmasa',upd='note, revision, updated_by_name va vaqt',hist='Oldingi audience saqlanadi. To‘liq tarix topilmadi.',journal='Roll yoki batch note.',side='Inventory invalidation.',back='Yangi matn.',flow=f)
action('output_note','scan','*>=','Rezka QRdan eslatmani o‘qish','note_scan','Audience va QR scope.','jnscan','jnscan jnread jnreq','Mutatsiya yo‘q.','receipt',side='Batch va roll note text+revision. Ko‘rinmasa null, permission o‘zgarishi yo‘q.',flow='jn_scan')


ent('journal_sync','Jurnal oynasini sinxronlash','owner × view × status × q × length','JournalCheckpoint(version, hashes) va vaqtinchalik baseline','Server qatorni sha256 ning 16 bayti bilan belgilaydi. Versiya tartiblangan hashes va next_offsetdan.','jnsync jnapi','Baseline yo‘q → snapshot → mos javob unchanged yoki o‘zgargan delta. Watch o‘zgarish bo‘lmasa 7s kutadi.','journal raw_pallet')
sts('journal_sync',"""none Baseline yuborilmagan.
same Joriy hashlar va version yuborilgan bilan bir xil.
stale Format valid, lekin yangi versiya yoki hashlar bor.""",kind='derived')
action('journal_sync','poll','none>same same>= stale>same','Journal sync response','prep','Qabul qiluvchi upserts va hash tartibini qo‘llay oladi.','jnsync','jnsync jnpg','Ma’lumotlar yozilmaydi.','journal',journal='Baseline yo‘q bo‘lsa snapshot, same → unchanged, stale → delta va base_version.',side='Yangi checkpoint. O‘chgan qatorlar yangi hashes tarkibida yo‘q.',flow='jn_sync')
action('journal_sync','mutate','same>stale stale>= none>-','Oynadagi qator yoki pagination o‘zgarishi','derived','Fingerprint yoki next_offset o‘zgargan.','','jnsync jnapi','Kuzatuvga signal. Checkpoint o‘qish vaqtida solishtiriladi.','journal',side='Keyingi poll delta.',flow='jn_sync')
cover('journal.completed.begin journal.active.receipt',vx='jnpg')
cover('order_note.none.write order_note.text.write order_note.text.clear order_note.cleared.write',vsxh='jnpg')
cover('order_note.text.clear',r='jnpg')
cover('order_note.none.write order_note.text.write',ng='jnpg jnvalidate')
cover('output_note.none.text',vxsgn='jnpg xp')
cover('output_note.public.restrict output_note.roles.text output_note.roles.all output_note.roles.private',vshx='jnpg')
cover('output_note.none.stock output_note.public.stock',vngxs='xp')
cover('output_note.public.scan',v='jnscope')
cover('output_note.roles.scan',g='jnpg')
pair('jnpg','order_note.none.write order_note.text.write order_note.text.clear order_note.cleared.write order_note.text.clear order_note.cleared.write')
pair('jnpg','output_note.none.text output_note.public.restrict output_note.roles.all')
pair('xp','output_note.none.text output_note.public.stock')
inv('jnsource','Jurnal roll hisobida ayni owner submitted kirimi, ilk receipt_posted va asl EPC asos. Alohida RPS current/history bir batchni ikkilantirmaydi.','journal rps receipt split cutting','journal.*.receipt journal.*.stop journal.*.split receipt.*.submit receipt.*.cut','DISTINCT ON batch va EPC, LATERAL earliest event. Direct cut receipt takrorini chiqaradi.','Cut master almashishi va ikki darajadan chuqur legacy splitda bog‘lanish noma’lum.','jnsource jncut jnpg','jnpg','Ikki bosqichli guided rootga ikkita order, so‘ng birini boshqa orderga biriktirish.')
inv('jncontrol','Order jurnalidagi active_batch_count statusdan hisoblanadi. Cancelled job va ishchi navbati turli filtrda.','cut_control cutting journal','journal.*.cancel_cut cut_control.*.cancel','Worker queue control_state ni, jurnal statusni tekshiradi.','Yagona cancelled pending ham active bo‘lib qoladi.','jncut jnpg cutread cutcontrol','','Cancel → sync → active/completed va queue birgalikda.','CONFLICT')
inv('jnrevision','Bir target va bitta expected revision uchun faqat bitta muvaffaqiyatli mutatsiya. Ko‘p targetda hammasi yoki hech biri.','order_note output_note journal','order_note.*.write order_note.*.clear output_note.*.text output_note.*.restrict output_note.*.stock','Advisory lock, revisionni tekshirish, barcha target sonini solishtirish, TX.','Audience edit va supplier text bir paytda stale bo‘lishi mumkin.','jnorder jnout jnstock jnreq','jnpg xp','Master private holatiga o‘tkazayotganida supplier ayni rev bilan ikki targetga yozadi.')
link('cut_control','journal','Cancel','Navbatdan yo‘qoladi, active hisobida qoladi.','jncut jnpg cutcontrol cutread','',level='CONFLICT')
link('receipt','journal','Submitted','EPC va birinchi receipt eventdan proyeksiya. Draft kirmaydi.','jnsource jnpg','jnpg')
link('split','journal','CuttingJob guided output','Bola orderi, width, measured kg va parent_epc ikki pog‘onagacha.','jncut jnpg')
link('output_note','receipt','Batch/roll matni','Audience va asl barcode bo‘yicha o‘qiladi. Bir xil source_receipt_id bola QRga o‘zicha matn bermaydi.','jnread jnscan jnspec','jnpg')
link('order_note','journal','Order eslatmasi','Order bo‘yicha umumiy revision va asl kirim havolasi.','jnorder jnapi','jnpg')
scenario('jn_note','Yozish → ikki parallel tahrir → bo‘shatish → qayta yozish','order_note.none.write order_note.text.write order_note.text.clear order_note.cleared.write','Ayni rev bilan ikkita editdan biri g‘olib. Clear expected=2, keyingi revision 3.','Matn bo‘sh bo‘lsa ham versiya qoladi.','Yangi revisionda yana 2000 belgigacha.','jnorder jnspec','jnpg',loop=True,boundary=True)
scenario('jn_stock','Master matni → supplier stale → supplier yangi revision','output_note.none.text output_note.public.stock','Ikki rulonli so‘rovda biri stale, boshqa ham yozilmaydi. Qayta tanlashdan so‘ng ikkalasi muvaffaqiyatli.','Birinchi roll rev2, ikkinchisi rev1.','Ruxsat va audiencega qarab o‘qiladi.','jnstock jnstocktests','xp',boundary=True)
spec('jn_race','Master va supplier ikkita rulonga bir xil revision olgan.','Master biriga Roles [], supplier ikkalasiga text yuboradi.','Faqat bittasi birinchi targetni o‘zgartiradi. Supplier xatosida boshqa target ham o‘zgarmaydi. Yangi scan audience bo‘yicha.','output_note.public.private output_note.public.stock','jnout jnstock jnread')
spec('jn_sync','Versiyali ikki qatorli journal.','Qator almashish, o‘chirish, bir xil hashes ammo yangi next_offset, so‘ng stale delta qaytishi.','Yangi tartib va pagination aniq. O‘chgan qator saqlanmasin, noto‘g‘ri baseline bo‘lsa to‘liq o‘qish kerak.','journal_sync.same.mutate journal_sync.stale.poll','jnsync jnpg')
