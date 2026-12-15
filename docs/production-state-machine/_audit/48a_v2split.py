VRS='f:raw_material_split/presentation/raw_material_split_'
VRSA='i:raw_material_split/mobile_api_raw_material_split'
VPADR='i:preparation/mobile_api_material_paddons'
VPU='pr:presentation/'
vanchors('vsp',(VRSA,(19,36),(103,125),(130,174)),(VRS+'screen',(85,126),158,(273,318)))
vanchors('vspissue',(VRSA,(40,81)),(VRS+'screen',(337,364)))
vanchors('vsplabel',(VRSA,(183,202)),(VRS+'history_screen',49,89),(VRS+'screen',(286,318),425))
vanchors('vxnew',(VPADR,(20,61),(82,97)),(VPU+'material_paddon_receipt_dialog',(210,246)),(VPU+'preparation_production_screen',429))
vanchors('vxpack',(VPADR,(135,178),(181,218),(221,270)),(VPU+'preparation_production_paddon_picker',201,275,(364,391)))
vanchors('vxissue',(VPADR,(296,315),(334,383),399),(VPU+'material_paddon_issue_dialog',(172,192)),(VPU+'material_paddon_details_sheet',420,(549,622)))
vtest('vsp','raw_material_split_test',[189,231,275,311,524,537,733,778,1003,1200,1523,1559,1784])
vtest('vxp','preparation_production_journal_test',[843,1058,1370,1563,1683,2425,2650])
par('split','GET/POST','raw-material-split/snapshot raw-material-split/source raw-material-split/split','Rezkachi yoki preparation guided → manba, en, fizik o‘lchovlar va printer.','Bola miqdorlari, parent, waste, request_id, kerak bo‘lsa plan yoki issue. Pending payload qayta ishlatiladi.','Source, ownership, width va balans. Bitta TX parent, packing va bolalar, assignment, waste va audit. Replay o‘sha ID bilan.','RawSplitResult.','_saved yangilanadi, pending bekor qilinadi, keyin print. Omborga yozilgandan keyingi printer xatosi alohida.','vsp spapi spbase spcommit spscope spguide spddl3','vsp231 vsp275 vsp311 vsp524 vsp537 vsp778 vsp1200 vsp1523 vsp1559 spref spdiff sppg')
par('split_issue','POST','raw-material-split/issues','Me’yoriy balans chiqmasa muammo formasi.','Sabab, waste, o‘lchovlar va request ID.','Issue yoziladi. Child stock alohida split bilan, o‘zgargan o‘lchovga eski issue o‘tmaydi.','RawSplitIssue.','Pending issue va pending cut alohida saqlanadi.','vsp vspissue spbase spapi spissue spcommit','vsp189 vsp231 vsp275 vsp311 spref spdiff')
par('split_label','POST','raw-material-split/print','Saved yoki history → QR chop.','split_id, child barcode, driver_url, printer va print_mode.','Saved natijadan o‘lchov bilan label.','Success yoki print error.','Yangi stock submit qilmay qayta chop mumkin.','vsplabel spapi spcommit','vsp733 vsp778 vsp1003 vsp1784 spprint')
par('xp_new','GET/POST','raw-material-paddons','Raw paddon receipt dialog → pending yoki yangi.','Paddon va contents, kg va o‘lcham, request identity.','Warehouse, role va group tekshiruvi, header, birliklar va kerakli stock.','Code, list read bilan yangi balans.','Successda dialog yopiladi, xatoda pending qayta o‘qiladi.','vxnew xpapi xpbase xpddl','vxp843 vxp1058 vxp1370 xp')
par('xp_pack','POST','preparation/production/paddon-options preparation/production/paddon-attach','Prepared roll picker → preview yoki batchlar.','code, receipt_names yoki batch_id/batch_ids va zarur bo‘lsa transfer_between_warehouses.','Receipt va warehouse scope, atomar attachment, kerak bo‘lsa ichki received.','Options selection yoki commit tasdig‘i.','Dialog result va pending retry.','vxpack xpapi xpattach xpbase','vxp1370 vxp2425 vxp2650 xp')
par('xp_inventory','POST','raw-material-paddons/roll-options raw-material-paddons/roll-attach','Inventory picker → eligible asset tanlash.','asset_refs va code.','Inventory roll scope, availability, bir xil warehouse va attachment.','Options yoki muvaffaqiyat.','Pending payload bo‘lsa aynan o‘sha tanlov tiklanadi.','vxpack xpapi xpinv xpbase','vxp2425 vxp2650 xp')
par('xp_issue','GET/POST','raw-material-paddons/issues','Paddon issue dialog → tanlangan birliklar, bo‘lib olish yoki butun.','Weights, destination va opening balance shartlari.','Unit lock, ochiq qoldiq tekshiriladi, issue, chiqarilgan QR va stock saqlanadi.','Issue va weights soniga mos labels.','Current scope bo‘lsa pop(issue), aks holda eski javob chetlatiladi. Xatoda pending.','vxissue xpapi xpissue xpview xpbase','vxp1563 xp')
par('xp_print','POST','raw-material-paddons/issues/print','Issue detail → yangi attempt, printer va confirm.','issue_id, barcode, action, attempt va previous_attempt.','Egalik va attempt tekshiruvi, printed flag.','attempt va printed.','Printer muvaffaqiyatidan keyin confirm. Uzilgan label historydan davom ettiriladi.','vxissue xpapi xpprint','vxp1683 xp','PARTIAL','tracksPrint=false bo‘lgan eski serverlarda faqat shu qurilma SharedPreferencesida saqlanadi.')
cover('split.new.cut',u='vsp537 vsp778 vsp1559')
cover('split.new.guided',u='vsp524')
cover('split.new.variance',u='vsp231 vsp275 vsp311')
cover('split.saved.retry',u='vsp275')
cover('split.saved.label',u='vsp733 vsp778 vsp1003 vsp1784')
cover('raw_pallet.none.create',u='vxp1058')
cover('raw_pallet.none.blank',u='vxp1370')
cover('raw_pallet.available.take',u='vxp1563')
cover('raw_label.none.start raw_label.printing.confirm',u='vxp1683')
# Separate legacy repack surface. No invented stock transitions for a disabled adapter.
ref('repackcfg','e:src/app_parts/build_admin_service','build_rezka_service','build_werka_service',(29,39))
ref('repackapp','e:src/app',(371,378),(470,472))
ref('repacklookup','l:werka/ports/home',(90,96))
ref('repackread','l:werka/lookup_service','stock_entry_lookup_by_barcode')
ref('repackpg','b:postgres_werka',(65,133))
ref('repackapi','a:rezka','source','split','split_client_prepare','split_client_confirm','ensure_rezka_access','source_by_barcode','lookup_error','rezka_error')
ref('repacksvc','l:rezka/service',(24,53))
ref('repackrule','l:rezka/service/normalize','from_request',(48,125))
ref('repackflow','l:rezka/service/flow','prepare_client_split','confirm_client_split','split',(115,147))
ref('repackrole','l:authz_catalog',25,(339,343))
group('e:src/app_tests',"""repackdb 236 DB config bilan ham repack_store yo‘q.
repacknone 256 Legacy client production wiringda ulanmaydi.""",'config')
group('l:rezka/service_tests',"""repok 15 Fake store bilan draft, print va submit.
repscrap 83 Scrap repackda, chop etilmaydi.
repbad 143 Brak warehouse QR olmaydi.
repqty 205 Chiqishlar summasi noto‘g‘ri.
replocal 244 Client prepare → tayyor EPClar bilan confirm, fake store.
repdup 284 Takrorlangan EPC rad.""",'adapter-double')
group('e:src/http/rezka_route_tests',"""rephttp 24 Fake lookup current stock.
repcommit 47 Fake lookup va repack store bilan ijobiy protokol.""",'http-double')
vanchors('vrep',('v:src/app/access/route_capabilities',95),('v:src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01',(665,666)),('f:management/presentation/widgets/management_navigation_drawer',(196,206)),('i:rezka/mobile_api_rezka',(4,78)),('f:rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01',(79,114),(370,417)))
vtest('vrep','app_route_capability_test',[251])
vtest('vreph','app_session_capability_test',[155])
role('repack','Vakolatli management foydalanuvchi','RezkaSplitManage, default ADMIN_ONLY','Bearer principal.','Alohida apparatus queue berilmaydi.','Werka submitted stock entry barcode.','repackrole repackapi')
repref='repackapi repackcfg repackapp repacklookup repackread repackpg repacksvc repackflow'
ent('repack','Management Rezka repack kirish nuqtasi','stock entry barcode va line_index','StockEntryBarcodeLookup va RezkaRepackStorePort. Default AppState da ishchi store yo‘q.','Eski rezka/split va amaldagi raw-material-split turli xizmatlar. Bu yerda ataylab faqat default configuration modellashtirilgan. ',repref,'LookupUnavailable. Test double ichida prepared va printed javoblari bor. Real submitted repack sifatida sanalmadi.','split')
state('repack','unavailable','Mounted handler. PostgreSQL va Empty lookupda stock_entries_by_barcode default LookupUnavailable. Repack store testdagina ulanadi.',repref,'configuration','IMPLEMENTED','adapter yo‘q')
guard('repack','Authenticated va capability. Manba doc_status=1, stock, warehouse va qty mos. Default lookup hamda submit porti yo‘q.','repackapi repackcfg repacklookup repackpg repacksvc','503 lookup_unavailable, agar lookup almashtirilsa commit NotConfigured.','repackdb repacknone')
for code,label in [('read','Source lookup'),('driver','Remote split'),('prepare','Client print prepare'),('confirm','Client print confirm')]:
    action('repack',code,'unavailable>D',label,'repack','Valid barcode.','repack',repref+' repackrule','Default yo‘lda mutationgacha yetmaydi.',flow='repack',deny='Default production adapter source so‘roviga LookupUnavailable beradi. 503. Fake port testlari bu cheklovni olib tashlaydi.')
par('repack','GET/POST','rezka/source rezka/split rezka/split/client-print/prepare rezka/split/client-print/confirm','Management drawer → /rezka-split → _loadSource.','Barcode, source va bo‘linmalar. Klient prepare, print, confirm yoki bitta split kutadi.','Har bir endpoint source_by_barcode qilishi kerak. Default implementatsiya LookupUnavailable. with_repack_store faqat cfg(test).','Haqiqiy konfiguratsiyada valid request 503. Fake store prepared yoki printed qaytaradi.','_showRezkaSubmitError yoki source xabari. Ishlab chiqarish ma’lumotiga haqiqiy write tasdiqlanmaydi.','vrep '+repref,'vrep251 vreph155 repackdb repacknone rephttp repcommit repok repscrap repbad repqty replocal repdup','CONFLICT','Manba va submit portlari haqiqiy AppState bilan taqqoslandi. Boshqa konfiguratsiya yoki deploy ishlashi UNKNOWN.')
anomaly('repack','unreachable transition','Management menusi source → repack.','Default AppState da har to‘rt yo‘lda lookup unavailable. Repack submit ham testdan tashqari konfiguratsiya qilinmagan.','Mavjud submitted holat deb hisoblanmagan. raw-material-split mustaqil xizmat.','vrep '+repref,'repackdb repacknone repcommit','CONFLICT')
finding('repack','P1','Management Rezka split yo‘li standart ERP adapterida yopiq','rezka.split.manage → drawer → barcode lookup.','V2 route mavjud. PostgresWerkaHomeLookup ham Empty ham default LookupUnavailable. 503 avval keladi. Repack store faqat testda ulanadi.','UNKNOWN. Bu menyu olib tashlanishi yoki xizmat ulanib turishi kerakligini egasi aniqlaydi.','Rolga ruxsat berilsa ham bu yo‘l orqali stockni bo‘lish yakunlanmaydi. Production queue va raw-material-split bundan mustaqil.','vrep '+repref,'vrep251 repackdb repacknone repcommit repok')
spec('repack','Default AppState, capability bor. Barcode berilgan, repack fake adapter qo‘yilmagan.','Source, direct split va local prepare hamda confirmni alohida sinash.','Har birida lookup_unavailable va 503. Stock, printer va repack draft yozuvi nol. Fake bilan amaldagi ijobiy testni alohida belgilash.','repack.unavailable.read repack.unavailable.driver repack.unavailable.prepare repack.unavailable.confirm',repref,'P1')
question('repack','Management dagi eski Rezka split menyusi faol bo‘lishi kerakmi?','Default ERP source lookup va repack store bilan yakuniy yozuvga yetmaydi.','vrep repackcfg repacksvc repacklookup')
rev('repack','Faqat fake adapterli xizmat modelida draft → printable QR → submit.','Driver failure paytida delete_rezka_repack_draft urinishi bor.','Avval chop bo‘lgan etiketka qaytmaydi. Submit xatosida draft delete chaqirilmagan.','Default service manba topmaydi. Amaldagi stock rollback haqida dalil yo‘q.','Ayni request uchun durable dedup isbotlanmagan.','repacksvc repackflow repackrule repackcfg','repok replocal repdup')
