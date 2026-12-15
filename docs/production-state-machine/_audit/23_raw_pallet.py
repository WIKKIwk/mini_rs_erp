ref('xpapi','a:preparation/paddons','paddon_actor','inventory_paddon_actor','raw_material_paddons','receive_raw_material_paddon','production_paddon_options','attach_prepared_rolls','attach_inventory_rolls','raw_material_paddon_issues','issue_raw_material_paddon','track_paddon_print')
ref('xpbase','d:paddons','UnitKind','validate','BalanceFilter','receive_raw_material_paddon','lock_paddon','scoped_paddon','paddon_material','paddon_code','receive_paddon_unit')
ref('xpview','d:paddons.sql',(14,34),(44,58),(64,73))
ref('xpissue','d:paddons/issues','quantities','issue_raw_material_paddon',(163,207),(221,269),(276,348),'issue_prepared_roll_for_split','release_prepared_roll','weigh_paddon_unit')
ref('xpprint','d:paddons/printing','PrintAction','track_paddon_print')
ref('xpattach','d:paddons/attachments','normalize_batch_ids','validate_roll_selection','attach_prepared_rolls','save_paddon_attachment','transfer_prepared_rolls','batch_rolls')
ref('xpinv','d:paddons/inventory_attachments','attach_inventory_rolls','require_inventory_packing_scope','inventory_rolls')
ref('xpddl','g:200',(1,13))
ref('xpup','g:204',(44,84))
ref('xpissuefk','g:202',1)
ref('xpinvddl','g:212',1)
tst('xp','t:raw_material_paddons',52,'Rol va jonli qoldiq, omborga packing, bo‘sh paddon, terma batch, qisman chiqim, yorliq attempt, transfer va upgrade (shu testdagi verify_* yordamchilari).','postgres')
ref('xptest','t:raw_material_paddons','verify','verify_material_inventory_packing','verify_cross_warehouse_packing','verify_empty_paddon','verify_prepared_roll_packing','verify_batch_packing','verify_partial_and_transfer','verify_paddon_upgrade')
role('xp','Tayyorlov masteri yoki ta’minotchi','PreparationAccess yoki yozishda GscalePrint, o‘qishda GscaleCatalogRead. Ta’minotchida issue destination uchun InventoryMovementManage ham.','Owner role/ref va assigned warehouse.','State destination faol.','Item group va custody ombori.','xpapi xpbase xpissue')
role('xppack','Tayyorlov masteri yoki ta’minotchi','Prepared packing faqat master. Inventory packing PreparationAccess yoki ta’minotchi GscaleCatalogRead + InventoryMovementManage + MaterialPaddonPack.','Ayni owner va warehouse.','Apparatga berilgan rulon bevosita packed emas.','Available, jismonan o‘z omborida va tanlovga mos.','xpapi xpattach xpinv')
guard('xpcreate','Haqiqiy warehouse assignment, name ≤80, kalit 8–128, jami ≤200, group/material scope. Bag yoki Roll, Roll da en va micron. Contents bo‘sh faqat master.','xpbase xpapi','Conflict, Invalid, Forbidden.','xp')
guard('xppack','XP- +16 hex. Prepared uchun yagona tanlov yoki 1–100 ta har xil batch, inventory uchun tanlangan rollar yaroqli. Yangi warehouse bo‘lsa ikkisi ham scope, ichki transfer Received.','xpattach xpinv xpbase xpapi','Stale, dubl, band yoki warehouse mismatchda rollback.','xp')
guard('xpissue','Aynan o‘z paddoni, issue_id yo‘q, jismoniy birliklar yetarli. 1–200 musbat weight. Qism uchun bitta birlik, open_unit_no va expected_open_kg birga, lockdan keyin avvalgi=kg+qoldiq. Prepared QR faqat bitta butun va o‘z omboriga.','xpissue xpbase xpapi','Conflict, Insufficient yoki Invalid.','xp')
guard('xpprint','Issue egasi, ombor va label barcode mos, raw_material_split_id yo‘q. Startda oldingi attempt mos, confirm faqat joriy attempt.','xpprint xpapi','Eski attempt conflict.','xp')
ent('raw_pallet','Xomashyo paddoni','XP-<16 hex>, p.id, owner va request_id','mini_raw_material_paddons, units, paddons.sql','Rezka mahsulot paddonidan alohida. Bu yerdagi empty qolgan birliklar sonidan kelib chiqadi.','xpbase xpview xpddl xpup','Bo‘sh yoki to‘ldirilgan kirim → packing → qisman/to‘liq chiqarish. Empty yana to‘lishi mumkin.','raw_unit material shipment journal split')
sts('raw_pallet',"""none Header yo‘q.|xpddl|absence
available remaining_count>0. remaining_kg nol bo‘lsa ham tortilmagan birliklar bo‘lishi mumkin.|xpview|derived
empty COALESCE(remaining_count,0)=0. Paddon ID saqlangan.|xpview|derived""")
facet('raw_pallet','held','available','issuable_count < remaining_count','Pending upgrade yoki band birlik ko‘rinishi mumkin. Issuable alohida tekshiriladi.','xpview xpup','xp')
for a,d,why in [('create','available','Contents bor.'),('blank','empty','Faqat tayyorlov masteri, contents bo‘sh.')]:
    action('raw_pallet',a,'none>'+d,'Xomashyo paddonini qabul qilish','xp',why,'xpcreate','xpbase xpapi xpddl','Header va tegishli birliklar transactionda.','raw_unit material',add='Header, bo‘lsa units, o‘lchanganlarga stock va tayyorlov receipt yo‘li',hist='Request va owner.',flow='xp_new',other='-',replay='Oldingi request JSON bilan mos bo‘lsa ayni ID, o‘zgarsa conflict.')
for a,description,flowid in [('pack','Tayyorlangan rulonlarni tanlash','xp_pack'),('inventory','Inventory rulonlarini qo‘shish','xp_inventory')]:
    action('raw_pallet',a,'empty,available>available',description,'xppack','Rulon IDlari va destination mos.','xppack','xpapi xpattach xpinv','Existing stock ID on_paddon bo‘ladi.','raw_unit material shipment',add='Units va attachment',upd='Stock status',hist='Receipt yoki asset refs. Kerak bo‘lsa internal transfer.',flow=flowid,other='-',back='Whole unpack yangi issue bilan.')
for a,when,dest in [('take','Olingandan so‘ng boshqa birlik yoki qoldiq mavjud.','available'),('empty','Oxirgi birlik butun olindi.','empty')]:
    action('raw_pallet',a,'available>'+dest+' empty>D none>-','Birlik chiqarish','xp',when,'xpissue','xpissue xpview xpapi','Header saqlanadi, agregat qayta o‘qiladi.','raw_unit material shipment',add='Issue, labels',upd='Units va stock',hist='Issue snapshot, transfer bo‘lsa ID bog‘lanishi.',flow='xp_issue',deny='Bo‘shdan yangi birlik olib bo‘lmaydi.',back='Prepared uchun qayta packing mustaqil. Issue bekor qilish topilmadi.')
ent('raw_unit','Xomashyo paddonidagi birlik','paddon_id, line_no, unit_no','mini_raw_material_paddon_units, stock_id, issue_id, opened, prepared_roll','Tortilmagan qop ham hisobdagi birlik. QR bilan kelgan tayyor rulon boshqa yo‘l.','xpbase xpissue xpissuefk xpview','Kirim yoki tayyor QRni olish → qisman/qayta tortish yoki to‘liq yechish.','raw_pallet raw_label material placement shipment split')
sts('raw_unit',"""none Ushbu ordinal yo‘q.|xpbase|absence
unweighed stock_id va unit_kg yo‘q, item_code bor, issue_id yo‘q.
packed stock_id mavjud, prepared_roll=false, opened=false, issue_id NULL.
prepared prepared_roll=true va issue_id NULL.
opened opened=true, issue_id NULL. Qolgan vazn stockda.
issued issue_id mavjud. Yangi unitga qayta packing mumkin.|xpissue|derived|IMPLEMENTED|Ayni ordinal yopiq.""",kind='derived')
for a,d,description in [('loose','unweighed','Kirim vazni keyin aniqlanadi.'),('weighed','packed','unit_kg berilgan.'),('attach','prepared','Existing QR. Faqat packed scope.')]:
    attach=a=='attach'
    action('raw_unit',a,'none>'+d,'Paddonga kiritish','xppack' if attach else 'xp',description,'xppack' if attach else 'xpcreate','xpbase xpattach xpinv','Unit row yoziladi.','raw_pallet material',add='Unit, weighed bo‘lsa stock.',flow='xp_pack xp_inventory' if attach else 'xp_new',other='-')
action('raw_unit','partial','unweighed,packed,opened>opened prepared,issued>D none>-','Qisman olish','xp','Olinadigan kg va remainder bor. Opened da expected ham mos. Birinchi o‘lchashda real total yangilanadi.','xpissue','xpissue xpbase','Parent on_paddon va qty=remainder. Qismga alohida QR.','material raw_label shipment',add='Issue, yangi portion stock va eventlar',upd='Asl unit opened=true va issue_id hali NULL',hist='Weighed delta = yangi jami − avvalgi. Split_out −kg.',flow='xp_issue',deny='Prepared faqat to‘liq. Issued qayta sarflanmaydi.',back='Yangi qoldiq bilan keyingi issue.')
action('raw_unit','whole','unweighed,packed,opened,prepared>issued issued>D none>-','Butun olish','xp','Remainder yo‘q, prepared bo‘lsa oldingi vazn bilan teng.','xpissue','xpissue xpbase','Unit issue_id bog‘lanadi. O‘z warehouse yoki zarur alohida movement.','material raw_label placement shipment',add='Issue, stock yo‘q bo‘lsa receipt',upd='Stock available, transferda reserved ham mumkin',hist='Ayni prepared barcode saqlanadi.',flow='xp_issue',deny='Avval berilgan unit qayta olinmaydi.')
action('raw_unit','cut','prepared>issued','Packed tayyor rulon kesiladi','split','Yaroqli packed QR.','sp_source','xpissue spcommit','Issue split transactionida saqlanadi, stock consumed yakuniga boradi.','split material',add='Issue, split va bolalar',upd='Unit va parent stock',hist='raw_material_split_id',flow='split',other='-')

ent('raw_label','Xomashyo chiqim yorlig‘ini chop etish dalili','issue_id + barcode, attempt','mini_raw_material_paddon_label_prints','Printerdan jismoniy isbot emas. Client yuborgan oxirgi urinish holati.','xpprint xpapi xpup','Yangi attempt → printed, kerak bo‘lsa CAS bilan boshqa attempt.','raw_unit material')
sts('raw_label',"""none Ushbu label bo‘yicha attempt yo‘q.|xpprint|absence
printing Attempt mavjud, printed=false.
printed Attempt mavjud, printed=true.""")
action('raw_label','start','none,printed,printing>printing','Yangi print attempt','xp','Oldingi attempt mos yoki birinchi urinish.','xpprint','xpprint xpapi','Upsert attempt va printed=false.','raw_unit',upd='Print state',hist='Joriy attempt saqlanadi, oldingi qiymat almashadi.',flow='xp_print',back='Keyingi urinish avvalgi attemptni ko‘rsatadi.')
action('raw_label','retry','printing,printed>=','Ayni attempt bilan Start takrori','xp','Ayni ID.','xpprint','xpprint','Joriy printed qaytadi.','raw_unit',flow='xp_print',other='-')
action('raw_label','confirm','printing,printed>printed none>D','Chop etilganini belgilash','xp','Joriy attempt mos.','xpprint','xpprint xpapi','printed=true.','raw_unit',upd='Label print state',flow='xp_print',deny='Urinish yo‘q yoki stale.')
action('material','pack','available>on_paddon','Ayni stokni yig‘ish','xppack','Existing stock omborda.','xppack','xpattach xpinv','Status on_paddon.','raw_unit raw_pallet',upd='Stock',add='Prepared unit',flow='xp_pack xp_inventory',other='-',back='Whole.')
action('material','pack_new','missing>on_paddon','O‘lchangan birlik kirimi','xp','Packed vazn bor.','xpcreate','xpbase','Alohida stock.','raw_unit raw_pallet',add='Stock, zarur receipt, event',flow='xp_new',other='-')
action('material','unpack','on_paddon>available missing>available','Ayni omborga butun yechish yoki yangi qism','xp','Issued QR erkin. Keyingi transfer bo‘lsa reserve ichki bosqich.','xpissue','xpissue xpbase','Prepared da ID o‘zgarmaydi. Portion va unweighed mustaqil stock oladi.','raw_unit placement shipment',add='Yangi bo‘lsa stock, issue',upd='Mavjudida available',flow='xp_issue',other='-',reverse=True)
action('material','portion','on_paddon>=','Qisman yechilgandagi parent','xp','Yangi remainder.','xpissue','xpissue xpbase','Asl stock on_paddon, qty = remainder.','raw_unit',upd='Qty, lot, paddon_issue_id',hist='O‘lchash va qism delta.',flow='xp_issue',other='-')
facet('material','pending_pallet','available reserved','paddon_pending_at_upgrade=true, eski bandlik bor','Transfer yoki assignment bo‘shashida restore triggeri, joy yoki boshqa statusda flag o‘zgaradi.','xpup xpview','xp')
cover('raw_pallet.none.create raw_pallet.none.blank raw_pallet.empty.pack raw_pallet.empty.inventory raw_pallet.available.take raw_pallet.available.empty',vx='xp')
cover('raw_unit.none.loose raw_unit.none.weighed raw_unit.none.attach raw_unit.opened,unweighed.partial raw_unit.opened,prepared.whole raw_unit.packed.partial',vx='xp')
cover('material.available.pack material.on_paddon.unpack material.on_paddon.portion material.missing.pack_new',vx='xp')
cover('raw_unit.prepared.cut',vx='sppg')
cover('raw_label.none.start raw_label.printing.confirm raw_label.printed.start',vs='xp')
cover('raw_label.printing.confirm',ng='xp')
pair('xp','raw_label.none.start raw_label.printing.confirm raw_label.printed.start')
pair('xp','raw_unit.packed.partial raw_unit.opened.partial raw_unit.opened.whole')
inv('part','Ochilgan birlikda oldingi miqdor = olingan + qoldiq. Prepared QR bo‘linmaydi, to‘liq ochilganda barcode o‘zgarmaydi.','raw_unit material raw_pallet','raw_unit.opened.partial raw_unit.opened,prepared.whole material.on_paddon.portion','Unit va stock lock, expected, fixed-point decimal.','Birinchi o‘lchashda actual bilan dastlabki tafovut mumkin, event saqlanadi.','xpissue xpbase xpview','xp','Ikkita parallel open_unit_no, eski expected bilan ikkinchisi rad.')
link('raw_unit','material','Whole, partial yoki bag','Available, portion child yoki on_paddon parent.','xpissue xpbase','xp')
link('raw_unit','shipment','Boshqa omborga yechish','Transfer xuddi shu transactionda. Received bo‘lsa label ombori destination.','xpissue mvnew','xp')
link('raw_pallet','raw_unit','Empty hisoblash','remaining_count va issuable_count alohida.','xpview','xp')
rev('unpack','Packed stock ishlab chiqarish Start uchun erkin emas.','Whole issue o‘z omboriga erkin qiladi. Partial parentni qoldiradi.','Issue, split, transfer va attempt dalillari qoladi.','Prepared bolaning split yoki consumptionidan keyin ayni unitga qayta issue yo‘q.','Request JSON mos bo‘lsa oldingi javob. Yangi request mavjud qoldiqni tekshiradi.','xpissue xpattach xpprint','xp sppg')
scenario('xpprint','Attempt 1 → confirm → attempt 2 → eski confirm','raw_label.none.start raw_label.printing.confirm raw_label.printed.start raw_label.printing.confirm','Birinchi true. Yangi CAS bilan false. Oxirgi amal GUARD-XPPRINT bo‘yicha rad, attempt 2 qoladi.','Asl issuance QR, hozirgi urinish.','Attempt 2 ni tasdiqlash mumkin.','xpprint xptest','xp',loop=True,boundary=True)
spec('xp_guard','Ochiq unit 15 kg va prepared QR yonma-yon.','5+10 ikki parallel so‘rov va prepared QRni qisman yechish.','Bitta yangi portion, ota 10, eskirgan expected rad, prepared QR butun qoladi.','raw_unit.opened,prepared.partial','xpissue xpbase')
