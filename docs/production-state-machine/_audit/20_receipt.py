GSC='e:crates/mini_rs_gscale_domain/src/'
ref('scaleddl','g:1',(637,656),(950,963))
ref('rpsddl','g:22',(3,16))
ref('scaleapi','a:gscale','material_receipt_print','require_material_warehouse_access')
ref('scalecat','a:material_catalog','normalize_material_batch_item','normalize_material_batch_update_item','normalize_material_receipt_item','preserve_preparation_formula','receipt_order_assignment','require_dimensions')
ref('rpsapi','a:rps_batch','start','state','update','stop','history','print','client_print_prepare','client_print_confirm','record_batch_print','fail_batch_after_operation_error','require_material_warehouse_access','authenticated_principal')
ref('rps','l:rps_batch/service','start','state','update','stop','record_late_error','fail_batch','record_print','material_receipt_request','from_principal','normalize_start','apply_update')
ref('rpsctx','l:rps_batch/service_parts/request_validation','validate_stop_context','validate_update_context','validate_print_context')
ref('rpspg','b:postgres_rps_batch','put','complete','list_completed','upsert_current_batch','reserve_batch_identity')
ref('scalejob',GSC+'jobs',(132,205))
ref('scalemin',GSC+'service',(20,21))
ref('scaleprint',GSC+'service/print','prepare_material_receipt_client_print','confirm_material_receipt_client_print','print_material_receipt_driver_first','print_material_receipt_driver_once_job_with_late_error','print_material_receipt_driver_once_job_strict','normalize_client_epc','require_single_material_receipt')
ref('scalerecord',GSC+'service/recording','record_parallel_material_receipt','record_confirmed_material_receipt','validate_existing_receipt','record_parallel_material_receipt_inner')
ref('rawreceipt','b:postgres_gscale_receipt_store','create_material_receipt_draft','submit_stock_entry_draft','delete_stock_entry_draft')
ref('rawrcptstock','b:postgres_gscale_receipt','upsert_raw_material_stock_tx')
ref('metalapi','a:metalayzer','authorize','warehouses','materials','material','complete')
ref('metalpg','b:postgres_gscale_receipt_store','mark_raw_material_metalayzer','metalayzer_materials')
group(GSC+'service_tests',"""gassign 37 Client order_assignment yasay olmaydi.
gdim 47 O‘lcham, item va yorliq.
gsaved 68 Asl barcode bilan qayta yorliq.
glen 91 Musbat bo‘lmagan uzunlik rad.
gpartial 106 Bitta dimension yetmaydi.
gmin 121 Kichik brutto yoki netto storegacha bormaydi.
gfirst 153 Sekin printer bilan parallel draft, printdan keyin submit.
gnotify 206 Muvaffaqiyatda warehouse notify.
gdupe 246 Nusxalar alohida mahsulot va EPC.
gprogress 324 Progress yorlig‘i xomashyo kirimi yaratmaydi.
glabel 389 Reprint asl QR, ombor va ownerni saqlaydi.
gclient 437 Tasdiqdan oldin client print uchun receipt yo‘q.
gmany 470 Bitta EPC bilan bir nechta mahsulot taqiqlangan.""")
group(GSC+'epc',"""gepc 92 EPC formati.
gsame 104 Bir xil timestamp uchun ketma-ket raqam.""")
group('a:material_catalog',"""grecipe 221 Formula snapshoti saqlanadi, boshqa order yoki itemga o‘tmaydi.
groll 249 Faqat Rulon scope o‘lchamlari.""")
group('e:src/http/gscale_route_tests/material_receipt',"""ghtay 16 Tayyorlov boshqa ombor uchun QR.
ghdirect 55 Parallel driver-first.
ghmat 101 Material ta’minotchi uchun print.
ghwidth 320 Katalog o‘lchami shart.""",'http')
tst('ghorder','e:src/http/gscale_route_tests/order_materials',171,'Boshqa order materiali yoki micron rad.','http')
group('e:src/http/gscale_route_tests/rps_batch',"""rpswh 18 Tayyorlov ombor tanlovi.
rpsflow 45 Start → state → stop.
rpsedit 156 Ochiq batch context o‘zgaradi.
rpsbad 288 Eski kontekst bilan print rad.
rpsprint 354 Faol batch print.
rpsmany 476 Bir nechta EPC va mahsulot.
rpsclient 574 Prepare → confirm, driver ishlamaydi.
rpsagain 669 Ochiq siklni almashtirish rad.
rpswait 700 Receipt submit kutiladi.
rpsrace 766 In-flight printdan keyin stop.
rpsfail 842 Print xatosi batchni yopadi.
rpsnone 994 Batchsiz print rad.
rpsitem 1013 Item va ombor shart.
rpslength 1032 Musbat length.
rpsroll 1116 Rulon o‘lchami shart.""",'http')
pgtests('gscale_receipt','grpg 17 Receipt, aniqlik va tuzatish.')
group('t:metalayzer',"""metall 203 Belgilanganlar listiga sarflangani ham kiradi.
metalmark 274 Scan, belgilash, qayta scan, stock o‘zgarmaydi.""",'http')
tst('metalpg','t:metalayzer',386,'Atomar belgilash va retry, boshqa fieldlar saqlanadi.','postgres')
role('metal','Metalayzer','Metalayzer rol va MetalayzerAccess','Biriktirilgan omborlardan biri.','Qo‘llanmaydi.','Barcode orqali stock.','metalapi metalpg')
role('rps','Tayyorlov masteri, ta’minotchi yoki tegishli vakolatli foydalanuvchi','RpsBatchManage','owner_key = role + birinchi bo‘sh bo‘lmagan ref, phone, display_name.','Orderli mahsulotda target bo‘yicha tekshiruv.','Tegishli warehouse, item, tayyorlov formula va order scope.','rpsapi rps scalecat')
role('scale','Kirim qiluvchi','GscalePrint yoki RPS yo‘lida RpsBatchManage','Principal role/ref, warehouse scope.','Assignment berilsa tekshiriladi.','Katalog, o‘lcham, kerak bo‘lsa order.','scaleapi rpsapi scalecat')
guard('rps_start','Ownerda active batch yo‘q. Nonempty item, warehouse, driver_url. Length >0 finite, o‘lchamlar, formula va katalog mos.','rps rpsapi scalecat','BatchAlreadyActive yoki InvalidInput.','rpswh rpsagain rpsitem rpslength rpsroll grecipe')
guard('rps_edit','Active, ayni batch_id va musbat expected_revision aynan mos. Formula bo‘lsa order va material almashtirilmaydi.','rps rpsctx scalecat','Conflict yoki BatchNotActive.','rpsedit grecipe')
guard('rps_print','Active, batch_id, expected_revision >0, expected_item_code, expected_warehouse aynan mos. Uzunlik musbat. Lifecycle read guard amal oxirigacha.','rps rpsctx rpsapi','ContextConflict, InvalidInput, BatchNotActive.','rpsbad rpsrace rpsnone')
guard('rps_stop','ID mos va musbat expected_revision. Active bo‘lsa ayni revision ham teng. lifecycle write guard.','rps rpsctx','ContextConflict yoki BatchNotActive.','rpsflow rpsrace')
guard('receipt','Warehouse va dimensions, tasdiqlangan catalog/order. Brutto va netto ≥0.100 kg, netto musbat tare bo‘lsa brutto − tare. print_count ≤100, bitta client EPCga 1.','scalejob scalemin scalecat scaleprint','Submitgacha rad.','gmin gpartial glen gassign groll ghwidth ghorder gmany')
guard('epc','Client EPC 24 hex, 30 bilan boshlanadi. Oldingi receipt topilsa assignment order/apparat/item/actor ref/formula va qiymatlar mos. Miqdor va o‘lcham tolerance 0.000001, warehouse va item case-insensitive.','scaleprint scalerecord','client_print_epc_invalid yoki already_used.','gepc gclient gmany')
guard('draft','Submit uchun name+draft, o‘chirilgan barcode emas, PG stock upsert va assignment INSERT birga muvaffaqiyatli.','rawreceipt rawrcptstock','Draft not found yoki rollback.','gfirst grpg')
guard('metal','O‘z warehouse, qty >0, status consumed va deleted emas. PG FOR UPDATE.','metalpg metalapi','NotFound, Forbidden yoki Unavailable.','metalmark metalpg')
ent('rps','RPS o‘lchash va chop etish sikli','owner_key, batch_id va batch_code','mini_rps_batches, mini_rps_batch_history, mini_rps_batch_identities','Bitta egaga joriy yozuv. Egadan boshqa uskunaga global limit bu modelda yo‘q.','rps rpsctx rpspg rpsddl','Start → Update/Print* → Stop yoki fail → history. Yangi sikl currentni almashtiradi.','receipt material journal')
sts('rps',"""none Yozuv yo‘q. GET bo‘sh inactive javob yaratadi.|rps|absence
active active=true, revision ≥1.
closed active=false, yakunlangan batch_id va history.""")
facet('rps','failed','closed','last_error va last_error_at to‘ldirilgan','Fail bilan yopilgan yoki kech xatoli sikl.','rps rpsapi','rpsfail')
facet('rps','formula','active closed','order_assignment.preparation_formula object','Ushbu buyurtma, item va snapshotni boshqa orderga o‘tkazib bo‘lmaydi.','scalecat rps','grecipe')
action('rps','start','none,closed>active active>D','Siklni boshlash','rps','Yangi identifikator va context.','rps_start','rps rpsapi rpspg scalecat','Joriy batch upsert, revision 1.','receipt',add='Batch code identity, current',hist='Oldingi completed history qoladi.',flow='rps_start',back='Stop.',deny='BatchAlreadyActive.')
action('rps','update','active>=','Contextni almashtirish','rps','Ayni active ID va rev.','rps_edit','rps rpsapi rpspg scalecat','Context yangilanadi, revision oshadi.','receipt',upd='Batch payload',other='D',deny='Faol sikl talab qilinadi.',flow='rps_edit')
for a,what,f in [('driver','Driver orqali qat’iy chop','rps_print'),('prepare','Client uchun yorliq yaratish','rps_prep'),('confirm','USB dan keyin tasdiqlash','rps_confirm')]:
    prep=a=='prepare'
    action('rps',a,'active>=',what,'rps','Yangi mahsulot, confirmda mos EPC.','rps_print receipt'+(' epc' if a=='confirm' else ''),'rps rpsapi scaleprint scalerecord rpspg','EPC va job tayyorlanadi. Receipt va batch print yozilmaydi.' if prep else 'Avval har mahsulot receipt submit, keyin record_print. Context revision o‘zgarmaydi.','receipt material journal',add='' if prep else 'Receipt va stock, zarur assignment',upd='' if prep else 'Batch.prints',hist='' if prep else 'EPC bo‘yicha dubl bo‘lmaydi.',side='Keyingi confirm mustaqil request.' if prep else 'Tayyorlov jurnal cache yangilanishi.',flow=f,other='D',deny='BatchNotActive.',replay='Ayni EPC bir marta yoziladi. Yangi driver print yangi EPC.')
action('rps','stop','active,closed>closed none>D','Siklni to‘xtatish','rps','In-flight amal tugagach. Closed holatida ID bilan ack.','rps_stop','rps rpsctx rpspg rpsapi','Active bo‘lsa false va revision oshadi.','journal',upd='Current va history upsert faqat active uchun',hist='Choplar saqlanadi.',flow='rps_stop',deny='Saved batch yo‘q.',back='Yangi Start, eski batch avtomatik faol bo‘lmaydi.')
action('rps','fail','active>closed','Operatsiyadagi print yoki confirm xatosi','derived','Kontekst tasdiqlangan. Strict print yoki confirm Gscale xato qaytardi, fail_batch shu IDga saqlana oldi.','rps_print','rps rpsapi rpspg','Active=false, revision+1, last_error va sana.','receipt journal material',upd='Current va history',hist='Avval muvaffaqiyatli bo‘lgan mahsulotlar saqlanadi.',flow='rps_print rps_confirm',other='-',back='Qayta boshlash mumkin. Avvalgi submitlar qaytarilmaydi.')
ent('receipt','Xomashyo kirim kvitansiyasi','name va unique EPC/barcode','mini_gscale_receipts, submit transaction','Printer javobi hamda kirim ikkita mustaqil dalil. Client prepare faqat EPC qaytaradi.','scaleddl rawreceipt scaleprint scalerecord','Draft → submitted yoki parallel print xatosida delete. Submit xatosi draft qoldirishi mumkin.','material allocation rps')
sts('receipt',"""absent Receipt mavjud emas.|scalerecord|absence
draft status=draft, submitted_at NULL.
submitted status=submitted va submitted_at bor.""")
action('receipt','draft','absent>draft deleted>-'.replace(' deleted>-',''),'Yangi EPC uchun draft','scale','Parallel driverda oldindan. Strictda printerdan yoki client tasdig‘idan keyin.','receipt','scaleapi rpsapi scaleprint scalerecord rawreceipt','Qabul uchun tayanch yaratiladi. Store barcode conflict bo‘lsa ham nondeleted uchun upsert qila oladi.','rps',add='mini_gscale_receipts',flow='gscale rps_print rps_confirm',back='Parallel print muvaffaqiyatsiz bo‘lsa draft o‘chadi.')
action('receipt','submit','draft>submitted submitted,absent>D','Draftni submit qilish','derived','Tasdiqlangan print, ayni draft.','draft','scalerecord rawreceipt rawrcptstock','UPDATE receipt va UPSERT stock, payload bo‘lsa assignment, event bir tranzaksiyada.','material allocation',add='Stock, optional assignment, raw event',upd='status, submitted_at',side='Warehouse notify. Submit xatosida oldingi draft qolishi mumkin.',flow='gscale rps_print rps_confirm',deny='Aynan draft topilmadi. Client retry alohida.')
action('receipt','retry','draft,submitted>submitted','Client tasdiqni takrorlaydi','rps','Active va ayni print context. Stock bor bo‘lsa oldingi receipt ID. Mos draft bo‘lsa submit.','rps_print epc','scalerecord scaleprint rpsapi rps','Oldingi stock borligida qayta INSERT yo‘q. Draft bo‘lsa submit.','material rps',upd='Zarur bo‘lsa draft va batch.prints',hist='EPC bo‘yicha dubl yo‘q.',flow='rps_confirm',other='-')
action('receipt','drop','draft>absent','Parallel driver xato yoki channel false','derived','Draft yaratilgan, muvaffaqiyat tasdiqlanmadi.','receipt','scaleprint scalerecord rawreceipt','DELETE faqat draftga.','material',delete='Receipt draft',reverse=True,flow='gscale',other='-',back='Yangi kirim.')
action('material','receive','missing>available deleted>D','Receipt submit','scale','Asl yangi EPC, draft.','receipt draft','rawreceipt rawrcptstock scalerecord','Kirim, status available. Guided bo‘lsa requires_rezka.','receipt allocation',add='Stock, receipt event, optional assignment',flow='gscale rps_print rps_confirm',deny='Deleted EPC qayta qabul qilinmaydi.',back='Faqat ruxsat etilgan stock correction yoki delete.')
action('allocation','receive','none>linked linked>D','Receipt bilan biriktirish','scale','order_assignment serverda qabul qilingan va receiptga kiritilgan.','receipt draft','rawreceipt scalecat','Shu submitda link yaratiladi.','material receipt',add='Assignment',flow='gscale rps_print rps_confirm',deny='Mavjud barcodega takroriy INSERT unique tekshiruvdan o‘tmaydi.',back='Guard bilan unlink.')
facet('material','metal','available reserved on_paddon in_use consumed deleted','is_metalayzer=true','Consumed bo‘lsa ham listda. Lookup va complete uchun yaroqsiz. Deleted listga ham kirmaydi.','metalapi metalpg','metall metalmark')
action('material','metallize','available,reserved,on_paddon,in_use>=','Metalayzer complete','metal','QR tegishli omborda, qty musbat.','metal','metalapi metalpg','False bo‘lsa is_metalayzer=true, status va qty saqlanadi.',upd='Stock flag, updated_at',flow='metal',other='D',deny='Yo‘q, consumed yoki deleted.',replay='True bo‘lsa takroriy UPDATE yo‘q.')
cover('rps.none.start',vas='rpsflow',gn='rpsitem rpslength rpsroll')
cover('rps.active.start',and_='rpsagain') if False else cover('rps.active.start',nd='rpsagain')
cover('rps.active.stop',vas='rpsflow rpsrace')
cover('rps.active.update',va='rpsedit',g='grecipe')
cover('rps.active.driver',vax='rpsprint rpsmany rpswait',gn='rpsbad')
cover('rps.none.driver',na='rpsnone')
cover('rps.active.fail',va='rpsfail')
cover('rps.active.prepare rps.active.confirm',vas='rpsclient')
cover('receipt.absent.draft receipt.draft.submit',vs='gfirst gnotify gdupe gclient',a='ghdirect')
cover('receipt.absent.draft',ng='gmin gpartial glen ghwidth ghorder')
cover('material.missing.receive material.available.edit',vx='grpg')
cover('material.available.metallize',vdx='metalpg metalmark')
pair('rpsflow','rps.none.start rps.active.stop')
pair('rpsclient','rps.active.prepare rps.active.confirm')
pair('gfirst gclient','receipt.absent.draft receipt.draft.submit')
link('rps','receipt','Strict print','Har mahsulotga EPC, submitdan keyin batch.prints.','rpsapi rps scalerecord','rpsmany rpswait')
link('receipt','material','Submit','Stock, dimensions, tayyorlov formulasi va kerakli assignment.','rawreceipt rawrcptstock','grpg')
inv('receipt','Bitta EPCga bitta kirim. Bir nechta mahsulotga alohida EPC. Prepare o‘zi kirim hisoblanmaydi.','rps receipt material','receipt.*.submit receipt.*.retry rps.active.driver rps.active.confirm rps.active.prepare','Unique barcode, single client print, EPC bo‘yicha recorded prints dedupe.','Driver-first javobi store natijasidan oldin. Bir vaqtda bir xil confirm yoki upsert collision.','scaleprint scalerecord rawreceipt rps','gclient gdupe gmany rpsmany','Bir xil EPC ikki PG connection va allaqachon in_use stock bilan tasdiq.')
scenario('rps_confirm','Prepare → Confirm → yana Confirm','rps.active.prepare rps.active.confirm receipt.submitted.retry','Ayni EPC va context bilan stock ID qaytadi. Stop yoki context update bo‘lsa oldingi confirm rad.','Asl stock va batch.prints.','Yangi EPC yoki Stop.','rpsctx rps scalerecord rpsapi',partial='rpsclient gclient',gap='Double confirm PG va Stop bilan poyga.',boundary=True)
finding('print_gap','P1','Printed javobi va kirim saqlanishi orasidagi uzilish','Gscale direct → printer OK → submit xatosi.','Direct parallel task javobdan mustaqil. RPS strict submitni kutadi. Print muvaffaqiyati stock borligini kafolatlamaydi.','Parallel rejim ataylab mavjud. Kech xatoni kim hal qilishi UNKNOWN.','QR chiqib, stock yaratilmasligi yoki draft qolishi mumkin.','scaleapi scaleprint scalerecord rawreceipt rpsapi','ghdirect gfirst rpswait','IMPLEMENTED')
spec('printed','Driver success, receipt store submit rad etadi.','Direct print va strict RPS bilan alohida takrorlash.','Direct javob va kech xatoni ajratish, RPSda fail, status, oldingi EPC va qayta scan natijasini tekshirish.','rps.active.fail receipt.draft.submit','scaleprint scalerecord rpsapi')
anomaly('rcpt_orphan','orphan_candidate','Sudden submit failure yoki idempotency race.','Receipt draft alohida commit, submit rollback bo‘lsa draftni umumiy tozalash kafolati topilmadi.','Clientning mos EPC retrysi bor. Direct draft uchun keyingi tiklash UNKNOWN.','scalerecord rawreceipt','gfirst','UNKNOWN')
