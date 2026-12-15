ref('spbase','l:raw_material_split','quantity','SplitCreate','validate_recorded_issue',(136,227),'SplitIssueCreate',(286,319))
ref('spguide','l:raw_material_split/guided','valid','cut','child')
ref('spscope','b:postgres_raw_material_split',(22,38),'guided_roll','load','resolve_source','allows_cut','validate_cut_orders','read_source','warehouse_scope')
ref('spcommit','b:postgres_raw_material_split','saved','split',(298,332),(342,444),(460,541),(545,598))
ref('spissue','b:postgres_raw_material_split','report_issue',(615,649),(662,676))
ref('spapi','a:raw_material_split','authorize','snapshot','source','split','report_issue','print','saved_print_request')
ref('spddl','g:97',(14,25))
ref('spddl2','g:100',(5,29))
ref('spddl3','g:242',1)
group('l:raw_material_split_tests',"""spref 3 Issue bilan ayni o‘lchovlar kerak.
spdiff 34 Farqni qayd etish va haqiqiy splitni ajratish.
spmin 100 Minimum en, aniq kesim.
spbal 127 Miqdor balansi.
spbad 160 Yaroqsiz o‘lchamlarni rad etadi.
spzero 174 Oddiy split musbat waste sharti.
spmeasure 188 Brutto, bobina va waste aniq talab qilinadi.
spname 217 Bola eni, meros micron.
splength 235 Metraj tekshiruvi.""")
tst('spprint','a:raw_material_split',238,'Saqlangan nom, brutto va bobina bilan reprint request.')
tst('spstage','b:postgres_raw_material_split',694,'Worker stage va joriy en.')
pgtests('raw_material_split','sppg 52 Atomarlik, konkurent retry, issue exception, child lineage, guided, packed, assignment va kesim jurnali.')
role('split','Homashyo rezkachi yoki tayyorlov ishchisi','HomashyoRezkachi + RawMaterialSplitAccess yoki faol TayyorlovIshchisi','Actor role/ref. Ishchida team orqali master va uning warehouse scope.','Guided uchun master sozlagan katta/kichik rezka va ishchi stage.','O‘z scope da kg, en va micron musbat, bo‘sh yoki chiqarilishi mumkin bo‘lgan packed QR.','spapi spscope spcommit')
role('split_issue','Homashyo rezkachi','HomashyoRezkachi + RawMaterialSplitAccess','Issue owner_ref aynan rezkachi.','Guided ruxsat etilmaydi.','Yaroqli manba, tanlangan barcode va o‘lchovlar.','spapi spissue spcommit')
guard('sp_source','Stock available yoki o‘z ombori paddonida unissued prepared_roll. Transfer yo‘q, rezerv yo‘q, placement omborda yoki berilmagan. Faqat tayyorlov masteri assignmenti istisno. Revision, kg, en va micron mos.','spscope spcommit','Stale yoki band rad.','sppg')
guard('sp_shape','request_id 8–128, 1–100 bola. Har birining brutto − bobina = net >0. Enlar yig‘indisi source dan oshmaydi. Oddiy buyurtmasiz en ≥355 mm, guided bo‘lmagan kesimda ortgan en <355. Order bo‘lsa kesim plani, en va metraj mos.','spbase spscope','O‘lchov, en, metraj, buyurtma yoki miqdor xato.','spmin spbad spmeasure splength')
guard('sp_balance','Oddiy kesimda source = Σnet + waste va waste >0. Guided trim=0 bo‘lsa waste=0 ham mumkin.','spbase spcommit spddl2','Teng bo‘lmasa oddiy commit yo‘q.','spbal spzero')
guard('sp_exception','Muammo qaydida 1–1000 belgili note, aniq chiqishlar, ≤64 belgili waste. Issue bilan commitda egasi, parent, barcode, revision, expected o‘lchovlar, barcha chiqishlar va orderlar, raqamli waste aynan bir xil. Invalid_waste son emasligicha davom eta olmaydi.','spbase spissue spcommit spddl2','Mismatch, Conflict yoki Forbidden.','spref spdiff sppg')
guard('sp_guided','Team, master va o‘z bosqichi. Large va small chegaralari, lanes soni, trim, input width, apparat, order tartibi va output width, 0 < length ≤ source. Assignment va issue yo‘q.','spguide spscope spcommit','guidance=blocked yoki finished, role/width/layout xatosi.','spstage sppg')
guard('sp_print','Actorning saqlangan natijasi va child. Godex/Zebra, label/rfid/both va original o‘lchovlar. Legacyda ikkala gross va bobina yo‘q bo‘lsa net va nol.','spapi spcommit','Issue yoki noto‘g‘ri output bilan chop bo‘lmaydi.','spprint sppg')
ent('split','Xomashyo rulonini kesish','parent_stock_id yagona, owner va request_id','mini_raw_material_splits, mini_raw_material_split_outputs','Tayyorlovdagi guided va alohida homashyo rezkachi yo‘li. Progress WIP Merge boshqa jarayon.','spddl spddl2 spddl3 spcommit spapi','Manba → yaroqlilik va reja → kesim → immutable natija. Yangi bola yana alohida manba bo‘la oladi.','material allocation raw_pallet split_issue waste team journal')
sts('split',"""new Ushbu parent uchun commit yo‘q.|spddl|absence
saved Parentga tegishli immutable kesim va outputs mavjud.|spcommit spddl|stored|IMPLEMENTED|Ayni ota uchun yakun. Reprint yoki retry mumkin.""")
for fl,desc in [('ready','cut bor va scope.allows_cut'),('blocked','cut yo‘qotilgan, invalid yoki mos worker/apparat yo‘q'),('finished','layout.cut → None, bitta lane')]:
    facet('split',fl,'new','guided_roll bor va '+desc,'GET source guidance.status='+fl+'.','spguide spapi spscope','spstage')
ent('split_issue','Kesishdagi tafovut qaydi','issue ID, owner_ref va request_id','mini_raw_material_split_issues va unique mini_raw_material_splits.issue_id','Qayd stockni o‘zgartirmaydi. Yaroqli farq aynan shu kesimga exception bo‘la oladi.','spbase spissue spddl2','Xabar → mos yangi commitga dalil yoki alohida tarix.','split material waste')
sts('split_issue',"""absent Hali qayd yo‘q.|spissue|absence
invalid_waste Raqamlashtirib bo‘lmagan waste. Ayni qayd bilan split yakunlanmaydi.|spbase|stored|IMPLEMENTED|Qayd tarixi. Tuzatilgan o‘lchovga yangi amal kerak.
zero_waste Waste=0, hali commit yo‘q.
missing_weight source − output − waste >0, hali commit yo‘q.
excess_weight source − output − waste <0, hali commit yo‘q.
used mini_raw_material_splits.issue_id shu qaydga ishora qiladi.|spddl2|derived|IMPLEMENTED|Bir marta ishlatilgan.""")
for k,why in [('invalid_waste','waste qiymati raqamga o‘tmadi'),('zero_waste','waste nol'),('missing_weight','musbat waste va musbat farq'),('excess_weight','musbat waste va manfiy farq')]:
    action('split_issue','record_'+k,'absent>'+k,'Muammo saqlash','split_issue',why+'.','sp_source sp_shape sp_exception','spbase spapi spissue','Kirimga tegmasdan alohida issue saqlaydi.','material split',add='Issue va response snapshot',hist='Sabab, o‘lchovlar, farq va owner',flow='split_issue',other='-',replay='Aynan bir xil request qayta beriladi. O‘sha keyga boshqa payload rad.')
action('split_issue','attach','zero_waste,missing_weight,excess_weight>used invalid_waste,used,absent>D','Muammo bilan yakunlash','split_issue','O‘zgarmagan raqamli qayd.','sp_exception sp_source sp_shape','spbase spcommit spddl2','Issue saqlanib yangi splitdan unga havola yoziladi.','split material',add='Split va FK',hist='difference_kg ishorasi bilan.',flow='split',deny='FK unique yoki sonli waste yoxud exact issue talabi bajarilmaydi.')

for a,desc,scope,extra in [('cut','Oddiy kesim','split','sp_balance'),('guided','Tasdiqlangan kesim bo‘yicha','split','sp_guided sp_balance'),('variance','Qayd qilingan tafovut bilan','split_issue','sp_exception')]:
    action('split',a,'new>saved saved>D',desc,scope,'Yangi request. '+('Guided, aynan tegishli tayyorlov ishchisi.' if a=='guided' else 'Guided emas.'),'sp_source sp_shape '+extra,'spapi spbase spcommit spguide spscope spddl2','Bitta transaction. Parent qty=0, consumed. Har bola yangi EPC, available. Tayyorlovda ko‘p lane bo‘lsa yana requires_rezka.','material raw_pallet allocation split_issue journal waste',add='Split, output rows, child stock, eventlar',upd='Parent va kerak bo‘lsa packed issue',delete='Mavjud tayyorlov assignmenti bolalarga ko‘chganda parent link',hist='Parent stock va barcode, source_paddon_code, owner, kg, waste, difference va split ID',journal='Order va kesim manbasi saqlanadi.',side='Warehouse/live va tayyorlov jurnal signal yo‘li.',flow='split',deny='Parent takroran band bo‘lmaydi. Ayni JSON retry alohida.',back='Reverse yo‘li topilmadi. Yangi child bilan yangi amal.')
action('split','retry','saved>=','Ayni so‘rovni qaytarish','split','Saqlangan owner role/ref, aynan request ID va bir xil JSON.','sp_retry','spcommit spddl3','Asl response JSON.','material',flow='split',other='-',replay='Boshqa JSON conflict.')
guard('sp_retry','Split saqlangan, scope owner va request mos.','spcommit spddl3','Conflict.','sppg')
action('split','label','saved>= new>D','Child reprint','split','Saqlangan natija child tanlangan.','sp_print','spapi spcommit','Stock o‘zgarmaydi.','material',side='Faqat label, printer xatosi mavjud splitni bekor qilmaydi.',flow='split_label',deny='Saved child yo‘q.')
action('material','cut','available,on_paddon>consumed','Kesimda parent yopish','split','Oddiy, guided yoki issue shartlari mos.','sp_source sp_shape','spcommit spscope spbase spddl2','Oddiy order sarfidan farqi qty ham 0 bo‘ladi.','split allocation raw_pallet',add='Bolalar, split_consumed va split_produced',upd='Status, qty va lineage',delete='Parent assignment bo‘lsa ko‘chadi',hist='O‘lchovlar, parent va owner.',flow='split',other='D',deny='SPLITTABLE talabi bajarilmadi.')
action('material','cut_output','missing>available','Kesimdan bola hosil qilish','split','Har bola uchun yangi EPC.','sp_source sp_shape','spcommit spbase','Yangi stock width, micron va gross/core bilan.','allocation split',add='Stock+output',hist='Parent va split ID.',flow='split',other='-')
action('allocation','cut','linked>none','Assignmentni bolalarga ko‘chirish','split','Aynan tayyorlov masteri assignmenti va oddiy split.','sp_source sp_shape','spcommit spscope','Parent linki o‘chib har bir bolaga shu order va apparat nusxalanadi.','material split',add='Har outputga yangi link',delete='Parent link',hist='parent_barcode va split_id.',flow='split',other='-')
cover('split.new.cut split.new.guided split.new.variance',vxsh='sppg')
cover('split.new.cut',gn='spbad spzero spmin spmeasure',g='spbal splength')
cover('split.new.guided',g='spstage')
cover('split.new.variance',gn='spref')
cover('split.saved.retry',vnd='sppg')
cover('split.saved.label',g='spprint')
cover('split_issue.absent.record_missing_weight',vdsh='sppg',g='spdiff')
cover('split_issue.missing_weight.attach material.available,on_paddon.cut material.missing.cut_output allocation.linked.cut',vx='sppg')
pair('sppg','split_issue.absent.record_missing_weight split_issue.missing_weight.attach')
inv('cut','Parent = bola nettolari yig‘indisi + chiqindi + ishorali farq. Har net = brutto − bobina. Farqqa issue FK kerak.','split split_issue material waste','split.new.cut split.new.variance split.new.guided split_issue.*.attach material.*.cut','Mikro-birlik, critical SQL CHECK, unique FK trigger va row lock.','Qaydda raqamli bo‘lmagan waste, eski revision, concurrent split. Oddiy order sarfini split kabi talqin qilish.','spbase spddl2 spcommit','spref spbal spmeasure spzero sppg','Paddondagi ota bilan concurrent split va issue, child QR qayta ishlatilishi.')
rev('cut','Split ota stockni 0 va consumed, bolalarni yangi available, linklarni boshqa barcodega o‘tkazadi.','Teskari split endpointi topilmadi. Saqlangan javobni retry yoki reprint qilish mumkin.','Parent, child, o‘lchov, owner, issue va ancestry qoladi.','Child boshqa ishga ketganidan keyin eski ota yana mavjud bo‘lmaydi. WIP unscan buni qamramaydi.','Aynan bir request JSON eski response, boshqa JSON collision, boshqa kalit bilan parent band.','spcommit spapi spddl spddl2','sppg spprint')
scenario('cut_issue','Muammo qaydi → o‘sha o‘lchovdagi split → retry','split_issue.absent.record_missing_weight split_issue.missing_weight.attach split.saved.retry','Birinchisi hech narsa sarflamaydi. Ikkinchisida numeric farq va o‘lchovlar saqlanadi. Retry asl JSON bilan.','Har bola ID bir xil, qayd parentga tegishli.','Alohida reprint, yangi child scan.','spcommit spissue spbase','',gap='Report va attach sinovi bor, aynan shu exceptionning retry qismi alohida ajratilmadi.',partial='sppg spref',boundary=True)
link('split','material','Kesish','Ota qo‘llanmaydi, bolalar alohida available. Multi-lane davom kerak.','spcommit spguide','sppg')
link('split','raw_pallet','Packed manba','Prepared unit fizik chiqadi, keyin parent consumed.','spcommit spscope','sppg')
link('split','allocation','Assignment merosi','Tayyorlov masterining nonguided commitmenti bolalarga o‘tadi.','spcommit spscope','sppg')
anomaly('invalid_waste','expected_terminal','Raqamga aylanmaydigan atxot issue yoziladi.','validate_recorded_issue numeric waste va o‘sha balance.waste talab qiladi. None bilan mumkin emas.','Bu alohida dalil. Tuzatib yangidan yozish yoki oddiy split.','spbase spissue','spdiff spref')
spec('cut_recovery','Ikki bosqichli guided layout, katta stanokdan keyingi bola ko‘p lane.','Bola bilan operator Start, so‘ng kichik rezka va oxirgi bola Start.','Oraliq stock requires_rezka bilan bloklanadi. To‘liq kesilgach mos yangi barcode ishlatiladi.','split.new.guided material.available.claim material.available.cut','spguide spcommit rawpg')
