ref('linktype','s:progress',(144,203))
ref('linkstat','s:progress_parts/statuses','OrderRunInputSourceKind','OrderRunInputStatus')
ref('linkinit','s:service_progress_support','start_session_payload','session_progress_links')
ref('links','s:progress_parts/rezka_frame_progress_input','order_run_input_links_from_payload','rezka_active_partial_rolls_from_payload','progress_batch_input_links_from_payload','rezka_merge_state_is_consistent')
ref('linkmer','s:service_progress_parts/merge_input_record',(117,139),(185,237),(241,271),(274,357),(374,411),(421,444))
ref('linkroll','s:service_progress_support_parts/batch_status_for_progress_action',(359,427),(448,496))
ref('linkre','p:reactivation_parts/preview',(149,168))
ref('scmount','p:scanned_wip_parts/operations','promote_input_tx')
ref('scdetach','c:scanned_wip','detach_scanned_input','remount_progress_input')
ref('sccons','p:scanned_wip','source_evidence','consumption','comparable','ownership','return_token',(397,471))
group('s:merge_lineage_payload_tests',"""lnorder 18 Splice tartibi, joriy manbalar round trip.
lndup 41 Ikki active yoki dublikat manba rad.
lnout 66 Output takror sequence ni olmaydi.
lnactive 92 Joriy input va mavjud manbalargina qabul qilinadi.""")
group('c:tests/progress_qr_lineage',"""lnsplit 88 Boshqa split yoki ayni orderdagi unrelated tarix chiqmaydi.
lnmerge 184 Faqat haqiqiy contributorlar.
lnlegacy 219 Umumiy session eski outputni merge ekaniga isbot emas.
lnmissing 257 Legacy manba yo‘q, butun orderga fallback qilinmaydi.
lncycle 278 Bitta session input qabul, sikl flag.
lnres 320 Aynan bog‘langan manbalarning materiallari.
lnun 385 Legacy materiallar unavailable, noto‘g‘ri snapshot rad.
lnlife 421 Start Pause Resume Complete bo‘ylab resurslar saqlanadi.""",'memory')
group('c:tests/service_flow_wip_route_continuity',"""rtpin 227 Takrorlangan laminatorda handoff → remove → Resume pin saqlanadi.
rtsource 366 Takrorlangan source uchun aniq keyingi occurrence.
rtcut 458 Eski QR keyingi muqobil kesishda.
rtmerge 519 Keyingi muqobil kesishga Merge. Eski processed, yangi in_use, bir session.
rtold 590 O‘zgargan targetda bir necha preview va actual Complete.
rtrace 711 Ikki alternative bir QRni ololmaydi.
rtpeer 758 Boshqa apparat boshqa batchni oladi.
rtid 783 Faqat QR va QR + IDga bir xil himoya.
rtedit 800 Waiting source yo‘qoladigan map o‘zgarishi rad.
rtmissing 849 Legacy producer yo‘q, aniq xato.
rtbranch 878 Explicit boshqa tarmoq bilan kengaymaydi.
rtused 933 Eski destination bilan band QR qaytmaydi.
rtowner 982 Remap assignment yoki strictni chetlab o‘tmaydi.""",'memory')
group('e:src/http/admin_route_tests/queue_progress/laminatsiya',"""lnlam 1375 Laminatsiya splice, begona order rad.
lncold 1380 Cold glue splice va order mosligi.""",'http')
guard('lineage','Bir paytning o‘zida ko‘pi bilan bitta InUse, batch ID va musbat sequence_no takrorsiz. Processed dagina processed_at bor. Partial rollda slot, kadr va generation > 0, barcha source lineage ichida va faol manba kiritilgan.','linktype links linkroll','ProgressInputInvalid yoki MergeInputNotAccepted.','lnorder lndup lnactive lnout')
guard('join','Ikkala kirim boshqa-boshqa, mos stage va order, keyingisi waiting. Lak va ko‘p mahsulotda layout_lanes mos. Rezka kadr vektori, laminatsiya contained soni mos.','linkmer merge frintent','MergeInputSame, MergeInputFrameCountMismatch yoki boshqa Merge xatosi.','rtmerge lnlam lncold')
ent('run_input','Run ichidagi kirim aloqasi','session_id × input_batch_id, sequence_no','payload_json.input_lineage[], legacy input_progress_batch_id','Kirimning ishlov navbatidagi holati. Manba progress_batch yoki opening_wip. Sarf va claim alohida o‘lchanadi.','linktype linkstat linkinit links scan','Start birinchi link yaratadi. Merge eski linkni yakunlab yangisini qo‘shadi. Finish joriy linkni processed qiladi. Return linkni olib tashlashi, oldingisini qayta ulashi mumkin.','session opening scan wip roll')
sts('run_input',"""absent Link yo‘q. Legacy alohida maydonni ham tekshirish kerak.|scan links|absence
in_use status=in_use, processed_at_unix bo‘sh.|linktype linkinit|payload
processed status=processed va processed_at_unix bor. Sarfga yakka dalil emas.|linktype linkmer sccons|payload""")
action('run_input','attach','absent>in_use','Start, qaytarilgan laminatsiya kirimi bilan Resume','queue','Mos tanlangan oldingi input.','lineage queue_input','linkinit start rswork','Birinchi yoki yangi band link, manba, stage, QR va vaqt.','opening wip session scan',upd='input_lineage va input_progress_*',hist='Startda sequence_no 1.',back='Checkpoint yoki unused return.',flow='queue',other='-')
action('run_input','join','absent>in_use in_use,processed>D','Keyingi kirim sifatida Merge','queue','Keyingi batch lineage ichida yo‘q.','merge join lineage','merge linkmer links','max(sequence_no)+1, QR va stage, active.','session roll wip opening scan',upd='input_lineage, merge_count, partial roll manbalari',hist='Bir session ID va progress event',back='Faqat unused return.',flow='queue',deny='Ayni batch allaqachon bor, takror Merge yaramaydi.')
action('run_input','splice','in_use>processed','Oldingi kirimga Merge ta’siri','queue','Yangi mos waiting kirim.','merge join lineage','merge linkmer','Eski link processed va vaqt.','session roll wip opening scan',upd='input_lineage',hist='Eski ID va sequence o‘zgarishsiz.',back='Sarfsiz bo‘lsa return yoki oxirgi kirim yechilsa promote.',flow='queue',other='-')
action('run_input','finish','in_use>processed processed>=','Complete yoki Reclose','queue','Mos joriy input. Oldingi processed linkka tegilmaydi.','lineage','linkroll output reclose','Mos link statusi va processed_at.','session wip opening',upd='run payload',hist='Barcha lineage saqlanadi.',back='Reopen yangi run ichida alohida link.',flow='queue reclose',other='-')
action('run_input','return','in_use,processed>absent','Sarflanmagan kirimni qaytarish','worker','Aynan tanlangan link.','scan_undo','scdetach scop sccons','Aloqa ro‘yxatdan chiqariladi, raqamlar saqlanadi.','session scan wip opening roll',upd='Surviving lineage va partial list',delete='Tanlangan link, oxirgisi bo‘lsa run',hist='Receipt va return event turadi.',flow='return_scan',reverse=True,other='-')
action('run_input','promote','processed>in_use','Faol link qaytarildi','worker','Faol yechilgach oxirgi qolgan processed.','scan_undo lineage','scdetach scop scmount','processed_at tozalanadi va kirim qayta mahkamlanadi.','session roll scan wip opening',upd='payload va batch',hist='Original QR va sequence.',flow='return_scan',reverse=True,other='-')
action('run_input','cancel','in_use>absent','Startni bekor qilish','worker','Bitta kirimli untouched Start.','cs_undo','csc csex','Session yo‘q, link ham unda edi.','session scan wip opening',delete='run',hist='Cancel audit',flow='cs',reverse=True,other='-')
action('run_input','inherit','absent>in_use:current absent>processed:old','Reopen da yangi linklar','worker','current — original joriy input qayta ochiladigan, old — boshqa yoki jismoniy qaytarilgan kirim.','re_resource','linkre reexec','Alohida run ichiga manbalar ko‘chiriladi.','session wip opening',add='Continuation run payload',hist='Original completed linklar tirik.',flow='reopen',other='-')
cover('run_input.absent.attach',vx='qsource rtmerge')
cover('run_input.absent.join run_input.in_use.splice',vsx='rtmerge lnlam lncold',ng='lnlam lncold')
cover('run_input.processed.return run_input.in_use.return',vrx='scanmerge')
cover('run_input.processed.promote',vrx='scanlater')
cover('run_input.in_use.cancel',vrx='csok')
pair('rtmerge','run_input.absent.attach run_input.in_use.splice')
ent('roll','Rezka uskunasidagi tugallanmagan fizik rulon','session_id, slot_index va generation','payload_json.rezka_active_partial_rolls[]','RezkaPartialRollStatus faqat active. Slot ro‘yxati Merge paytida kerak bo‘lsa yaratiladi. Faqat ro‘yxat yo‘qligidan mashina bo‘sh degan xulosa chiqmaydi. O‘lchangan fizik QR uchun output va wipga qarang.','linktype linkroll linkmer','Birinchi splice → slotlar. Keyingi splice manbani qo‘shadi. Butun RollComplete generationni oshiradi. Complete ro‘yxatni bo‘shatadi.','run_input output session scan frame')
sts('roll',"""absent Slot metadata yo‘q yoki Complete uni tozalagan.|linkinit linkroll|absence
active status=active, slot_index > 0, generation > 0, contained_kadr_count > 0.|linktype links|payload""")
facet('roll','many','active','source_input_batch_ids soni > 1','Batch output provenance uchun mazkur slot contributorlarini tanlaydi.','linkroll linkmer','lnorder lnactive')
action('roll','splice','absent>active active>=','Rezka Merge','queue','Joriy rulon va kadrlar mos.','merge join lineage','linkmer linkroll','Yetishmasa generation=1. Yangi batch har slotga bir marta.','run_input session scan',upd='partial rolls, source_input_batch_ids',hist='Avvalgi manbalar va WIP start vaqti.',back='Sarfsiz QRni qaytarish.',flow='queue')
action('roll','record','active>=','Alohida karta yozish','queue','record_index bor.','frcycle','frwrite linkroll','Butun sikl chegarasi bosilmaydi.','frame output',upd='Report boshqa maydonda',hist='Generation, manba va vaqt turadi.',flow='queue',other='-')
action('roll','advance','active>=','Butun RollComplete','queue','Individual record emas.','frame lineage','linkroll frwrite','generation +1, vaqt yangilanadi.','frame output session',upd='Source ro‘yxatida hozirgi input qoladi.',hist='Yopilgan outputning eski provenance saqlanadi.',flow='queue',other='-')
action('roll','unscan','active>=','Kirimni yechish','worker','Boshqa kirim qolyapti.','scan_undo','scdetach scop','Slot manbasidan tanlangan ID o‘chadi. Qolgan faol input qayta kiritiladi.','run_input session scan',upd='partial roll sources',flow='return_scan',reverse=True,other='-')
action('roll','complete','active>absent','Finish','queue','Sikl yopish.','queue_output lineage','linkroll output','Partial rolls bo‘shatiladi.','output session',upd='payload',delete='Aktiv slotlar',hist='Output manbalari va progress yozuvlari qoladi.',flow='queue',other='-')
inv('merge','Splice bitta faol input qoldiradi. Chiqimdagi source linklar mavjud, noyob va tegishli slotdan olinadi.','run_input roll wip opening session output','run_input.*.join run_input.*.splice run_input.*.return run_input.*.promote roll.*.advance roll.*.complete','Link parser, kadr va lak mosligi, source validator.','Eski payloadda aniq source bo‘lmasa sarfni chiqarib bo‘lmaydi.','links linkmer linkroll scdetach sccons','lndup lnorder lnactive lnout rtmerge lnmerge lnlegacy','Uch rulon, o‘rtadagisini qaytarish, RollComplete, Merge, Finish va har bir QR tarixi.')
spec('join','A+B+C, uchta teng kadrli batch, hali chiqim yo‘q.','B ni return, D ni Merge, RollComplete va Finish.','A,C raqami o‘zgarmaydi. D max+1. Birinchi chiqim source A,C,D, yangi generation faqat D. B waiting.','roll.active.unscan roll.active.splice roll.active.advance roll.active.complete','linkmer linkroll scdetach')
rev('merge','Eski in_use → processed, yangi waiting → in_use. Har qisman rulonga source qo‘shiladi.','Ishlatilmagan bittasini chiqarish mumkin. Joriy chiqsa oxirgi qolgan oldingi input ko‘tariladi.','Eski progress eventlari, sequence bo‘shliqlari va receiptlar turadi.','Output lineage yoki noaniq legacy o‘lchov tanlangan input qaytishini to‘sadi.','Token retry mavjud receiptni tasdiqlaydi. Butun Merge uchun umumiy undo topilmadi.','sccons scdetach scop linkmer scmount','scanmerge scanlater scanlegacy')
link('run_input','roll','Merge','Eski processed bo‘lsa ham hali tugallanmagan slotda uning material ulushi bor.','linkmer linkroll','lnorder lnactive')
link('roll','output','Finish, RollComplete','Physical source ro‘yxati frame_index bo‘yicha tanlanadi. Keyin partial metadata tozalanadi yoki generation o‘zgaradi.','linkroll frwrite','lnsplit lnmerge')
