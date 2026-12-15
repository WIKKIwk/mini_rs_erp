ref('rawddl','g:1',(489,498),(658,680),(711,747))
ref('rawddl2','g:204',(4,18),(20,31))
ref('rawtype','c:materials/implementation','RawMaterialStartPolicy','ApparatusMaterialRule','RawMaterialAssignment','RawMaterialStartRequirements')
ref('rawkind','c:store_port','RawMaterialStockTransitionKind')
ref('rawrule','c:materials/support','normalize_rule','rule_matches','material_requirement_match_count_by','try_match_material_assignment','parse_material_barcodes')
ref('raworg','c:materials/implementation_parts/raw_material_assignment_orders','raw_material_intake_is_available','unlink_raw_material_assignment_under_queue_guard','assign_raw_material_to_order','receive_raw_material_for_active_order','prepare_raw_material_assignment')
ref('rawstart','c:materials/implementation_parts/prepare_apparatus_queue_action_with_material_scan_and_progress','prepare_apparatus_queue_action_with_material_scan_and_progress','resume_material_requirements','print_transfer_can_reuse_materials','validate_material_scan','laminatsiya_material_scan_can_be_skipped_for_wip')
ref('rawreq','c:materials/implementation_parts/build_raw_material_start_requirements_refs','build_raw_material_start_requirements_refs',(24,61))
ref('rawend','c:prepared_queue_action','settles_completion_materials','attach_start_materials')
ref('rawexec','h:queue_action_execution','execute_queue_action',(98,130))
ref('rawapprove','s:service_completion',(186,211))
ref('rawsave','p:materials/rules','save_raw_material_assignment_tx','delete_raw_material_assignment','ensure_assignment_stock_available')
ref('rawmove','p:materials/rules','transfer_raw_material_assignments_tx','ensure_assignment_transferable','validate_reused_print_materials_tx')
ref('rawpg','p:materials/stock','apply_raw_material_stock_transitions_for_event_tx',(102,152),'bind_lamination_input_roll_tx','mark_raw_material_stock_in_use_tx','mark_raw_material_stock_consumed_tx')
ref('rawsettle','p:materials/stock','settle_completion_raw_materials_tx',(240,267),'unlink_unused_raw_material_assignments_tx')
ref('rawevent','p:materials/stock_parts/raw_material_assignment_owners_tx','raw_material_assignment_owners_tx','stock_transition_event_draft','ensure_stock_transition_rows_affected')
ref('rawrecover','b:postgres_raw_material_events',(197,251))
ref('rawre','p:reactivation','reactivation_raw_materials',(51,68),(98,132))
ref('rawrc','p:reactivation/reclose',(349,401))
ref('rawapi','h:raw_materials_parts/raw_material_assignments','raw_material_assignments','require_tayyorlov_order_scope','raw_material_assignment_orders','raw_material_assignment_candidates')
ref('rawsize','h:raw_material_details','fill_raw_material_assignment_input','fill_raw_material_assignment_for_stock','require_material_item_group_scope','validate_rulon_size_for_apparatus_map','rulon_width_bounds','rulon_width_restriction_applies','roll_width_mm')
ref('rawintake','h:raw_materials_parts/raw_material_intake_candidates','raw_material_intake_candidates','raw_material_intake','raw_material_unlink_stock_guard','record_raw_material_unlink_event','raw_material_assignment_quantities')
ref('raweligible','h:raw_materials','raw_material_execution_status','stock_eligibility','roll_execution_status','state_placement_matches_apparatus')
ref('rawread','h:raw_materials_parts/scan_read','load','usable_barcodes','response')
ref('rawedit','h:raw_materials_parts/raw_material_stock','raw_material_stock','delete_material_scoped_raw_material_stock','update_material_scoped_raw_material_stock')
ref('raweditpg','b:postgres_gscale_receipt_store_parts/update_stock_entry','update_stock_entry','soft_delete_stock_entry',(169,229))
ref('rawdelivery','h:raw_material_start_receipt','raw_material_start_receipt','receipt_context')
ref('rawwork','h:worker_material_use','worker_material_use',(45,85),(107,131))
ref('rawworkdb','p:worker_material_use','use_worker_material',(102,188),'validation_snapshot','receive_assigned_material_tx')
ref('mreqapi','h:material_link_requests','worker_scope','eligible_candidates','selected_candidate_groups','material_link_requests',(198,263),(273,322))
ref('mreqpg','p:material_link_requests','can_decide','can_read','validate_selection','get','create','decide','cancel','invalidate','deliver_pending','reconcile_tx')
ref('mreqddl','g:114',1)
group('c:materials/support',"""mid 281 Qat’iy kanonik ID.
mdiff 307 Har bir slotga alohida assignment.
mborrow 330 Ikkala matching natijasi bir xil.
mopt 369 Optional qoidada guruh saqlanadi.
mmix 389 Aralash policy rad.""")
group('p:materials/stock_tests',"""mzero 20 Nol yoki kam qator yangilangan bo‘lsa xato.
mkey 36 Sarf kalitida apparat ham bor.""")
tst('msettle','p:materials/stock_tests',82,'Complete ishlatilganini sarflaydi va ortiqchasini joyida uzadi.','postgres')
group('p:materials/rules_tests',"""mfree 4 Available va bo‘sh reservation shart.
mused 20 Consumed transfer rad.
mtransfer 40 Ikkala kanonik apparat eventda.
moldid 111 Eski display snapshot saqlanadi.""")
group('h:raw_material_assignment_quantity_tests',"""mchild 4 Kesilishi kerak rulon va bola farqi.
mqty 44 Received, consumed, remaining yig‘indisi.
mloc 65 Apparat nomi bilan staging o‘tmaydi.""")
group('h:dimension_tests',"""mwidth 4 Strukturali en ustun.
mlegacy 22 Eski matndan en.
mby 32 Tayyorlov masteri faqat en chegarasini chetlab o‘tadi.""")
httptests('raw_materials/assignment_flow',"""maorders 5 Faqat faol buyurtmalar.
mabatch 87 Taminotchi batch bog‘laydi.
mafree 203 Faqat assignable stock.
masort 360 Eng kichik ortiqcha bo‘yicha tartib.
mamatch 456 Mos buyurtmalar.
maflow 577 Biriktirish, scan sharti va Start.
mano 1431 Biriktirilmagan guruh rad.""")
httptests('raw_materials/stock_and_rolls',"""mkeep 4 Lamination roll Complete keyingi WIPga materialni qoldiradi.
mother 99 Boshqa buyurtma reservation bilan Start rad.
mrollback 216 Muvaffaqiyatsiz Start stockni band qilmaydi.
mprint 319 Pechat rulon o‘lchami.
moptional 494 Optional rulon biriktirilgandan keyin scan majburiy.
mlam 731 Laminatsiya uchun en oralig‘i.
mparent 884 Parentdan child scope.
mfix 1041 Erkin stockni ID o‘zgarmasdan tuzatish.
mdelete 1124 O‘z doirasida faqat erkin stockni o‘chirish.
mrep 1269 Tayinlangan xomashyo QR ni qayta chop etish.""")
httptests('raw_materials/unlink',"""munlink 4 Startdan avval uzish.
mlock 115 Ishga olingan stockni uzish rad.""")
group('h:material_link_requests',"""mselect 348 Tanlov yuboriladigan rollar va qabul qiluvchilarni chegaralaydi.
mempty 367 Bo‘sh, dubl yoki stale rad.""")
tst('mperm','b:tests/material_link_requests',70,'So‘rov egasi, mover va aniq tanlov.')
pgtests('material_link_requests','mreq 103 Shared card, explicit selection va stale tiklash.')
pgtests('worker_material_use','mwork 36 Rol, placement, o‘lcham va atomar commit.')
tst('mlopt','p:lamination_optional_materials_tests',23,'Laminatsiya yakunida optional material.','postgres')
role('rawassign','Material ta’minotchi, tayyorlov masteri yoki vakolatli menejer','Mutatsiya RawMaterialAssign','Tayyorlovda order doirasi, ta’minotchida warehouse, item group va apparat.','Order xaritasida mos kanonik apparat.','QR stock va tegishli group.','rawapi rawsize rawintake')
role('rawedit','Material ta’minotchi','MaterialTaminotchi + RawMaterialAssign','Warehouse va item group scope.','Qo‘llanmaydi.','Stock barcode.','rawedit raweditpg')
role('mworker','Aparatchi','Aparatchi + ApparatusQueueManage','Requester ref.','Apparat tayinlangan, order biriktirish uchun faol.','Shu apparat uchun yaroqli placement.','mreqapi rawwork')
role('mmover','Murojaat yo‘llangan material ta’minotchi yoki admin workspace','RawMaterialAssign + can_decide','mover_ref yoki workspace manager.','Request dagi apparat.','Nomzodlar ichidan aniq ro‘yxat.','mreqapi mreqpg')
guard('massign','Kanonik va faol order/target, bir variant yoki tanlov, barcode + item + group. Biriktirishda item scope, ruxsat bo‘lsa rulon eni, mavjud available stock, bo‘sh reservation va yagona barcode.','rawapi rawsize rawsave raworg rawrule','AlreadyAssigned, InvalidInput, StockUnavailable yoki moslik xatosi.','qassign mfree mid mby mwidth mparent mprint mlam mano maorders mafree')
guard('mdelete','Available, rezervsiz, assignment yo‘q. DELETE da transfer_id bo‘sh, stock ombori va mavjud joylashuv ayni kutilgan omborda.','rawedit raweditpg','raw_material_stock_locked / not_found','mfix mdelete')
guard('munlink','Order va barcode bo‘yicha topilgan, kanonik ID mos, stock available yoki on_paddon. Stock yo‘q bo‘lsa PG o‘chira oladi, ta’minotchi HTTP guarddan o‘tolmaydi.','rawintake rawapi rawsave','raw_material_assignment_locked yoki not_found','munlink mlock')
guard('mtrans','Yangi target uchun qoida va ko‘chirish shartlari, consumed yoki boshqa orderning in_use materiali yo‘q.','rawmove transfer','Ko‘chirish rad.','mused mtransfer qtransfer')
guard('mscan','Assigned mavjud bo‘lsa optional ham scan oladi. normalized, unique, assigned ichida. StateAll da staged bilan to‘liq teng va bo‘sh emas. RequirementGroups da har slotga alohida mos assignment, yetarli scan. Laminatsiyada assignments bo‘lmasa yaroqli oldingi yoki opening WIP Start istisnosi.','rawstart rawreq rawrule rawread raweligible','Required / Mismatch / NotReady.','qgroups qmaterial qoptional mdiff mborrow mopt moptional maflow')
guard('mclaim','Assignment order va canonical ID mos, requires_rezka yo‘q, PG available yoki shu orderdagi in_use. Har barcodega bitta stock qatori. Transfer reuse alohida.','rawpg rawexec rawevent rawmove','RawMaterialStockUnavailable','mother mzero mrollback mchild')
guard('mintake','ApparatusQueueManage va assigned. Bu order apparatidagi assigned QR staged, available, rezervsiz. in_progress yoki paused, control active, flexo_lak emas.','rawintake raworg qstat','NotReady yoki OrderNotActive.','qextra mloc')
guard('mworker','worker_scope, coherent active configuration, worker_material_assignment_allowed. Revision, map, placement_version ≥1 va snapshot qayta tekshiriladi. Active control hamda pending/print_preflight/in_progress/paused.','rawwork rawworkdb mreqapi','GET disabled yoki POST rad.','mwork')
guard('msettle','Oddiy Complete faqat stage_work_report_submitted=true. Approval alohida. Assignmentlar bo‘yicha barcha stock topiladi. in_use/consumed aynan shu orderniki. Available/on_paddon da boshqa reservation yo‘q.','rawend rawexec rawapprove rawsettle rawevent','Bitta xato butun settlementni to‘xtatadi.','msettle mkeep mzero mlopt')
guard('mreverse','Mavjud assignment, ID, item va qty mos, order reservation, qaytarilmagan consumption_posted stock dalili session vaqtida yoki reclose-source bilan, |delta+qty| ≤ 0.000001. Lamination raw_released istisno.','rawre reexec','resource_unavailable','reraw refilm rerem')
guard('mlink','Requesterga apparat tayinlangan. Bir yoki ko‘p har xil barcode joriy nomzodlardan, mover bo‘yicha guruh.','mreqapi mreqpg','Bo‘sh, duplicate, stale tanlov rad.','mselect mempty mperm')
guard('mdecide','Pending, ruxsat, approve da aniq bo‘sh bo‘lmagan subset hamda order va placementlar qayta mos, hali muddati bor.','mreqpg mreqapi','Wrong principal rad. Yakuniyga retry joriy suratni oladi.','mperm mreq')
guard('mcheck','Pendingda map released yoki in_progress va control aktiv. Eski har bir stock ID, barcode, location, placement version, mover bir xil. So‘ng UTC now ≥ expires_at.','mreqpg','Avval stale, so‘ng expired, aks holda pending.','mreq')
ent('material','Xomashyo stocki','stock.id va normallashtirilgan barcode','mini_raw_material_stock, mini_raw_material_events','Fizik rulon yoki materialning ombor holati. Nomenklatura, attachment va placement mustaqil.','rawddl rawddl2 raweligible rawpg','Kirim yoki kesish → available, ba’zan on_paddon → biriktirish → in_use → consumed. Transfer reserved. Bo‘sh stock uchun delete.','allocation usage placement session order raw_pallet split')
sts('material',"""missing Ko‘rsatilgan barcode uchun stock yo‘q.|raweligible|absence
available status=available. Assignment bo‘lishi mumkin.
reserved status=reserved. Transfer bilan band, reserved_order_id emas.|moveraw rawddl2
on_paddon status=on_paddon. Xomashyo paddonida jismoniy band.
in_use status=in_use. Ish uchun reserved_order_id va in_use_order_id.
consumed status=consumed. Ish, kesish yoki qoldiq manbasi sarflangan. qty atributini o‘qib bo‘sh qoldiq chiqarilmaydi.
deleted status=deleted. Oddiy qayta kirim yopiq.|raweditpg rawreceipt|stored|IMPLEMENTED|Ushbu barcode uchun terminal.""")
facet('material','assigned','available on_paddon in_use consumed','mini_raw_material_assignments lower(barcode) mavjud','Nomzod filtri, correction va qayta biriktirishga ta’sir qiladi.','rawsave rawintake raweditpg','mlock munlink')
facet('material','cut_first','available','payload.requires_rezka=true','Assigned bo‘lsa ham ishga olish SQLdan o‘tmaydi.','rawpg rawrcptstock','mchild')
facet('material','staged','available in_use','Physical placement kanonik apparatga mos','Staged barcode to‘plamiga kiradi. Group policy bilan farqlanadi.','rawread raweligible','mloc')
for flag,desc in [('needs_cutting','roll_width > maximum + EPSILON'),('width_mismatch','roll_width + EPSILON < minimum'),('dimensions_missing','en aniqlanmagan, musbat yoki finite emas'),('compatible','Rulon emas, allowance yo‘q yoki en oraliqda')]:
    facet('material',flag,'available','Rezerv yo‘q, qty > 0. '+desc+'.','execution_status. Faqat compatible odatdagi Start uchun yaroqli.','raweligible rawread rawsize')
facet('material','unavailable','missing available reserved on_paddon in_use deleted','Stock yo‘q yoki boshqa order in_use yoki consumed bo‘lmagan stock available/rezervsiz/qty>0 shartini bajarmaydi','Start nomzodi emas.','raweligible rawread','mother')
ent('allocation','Xomashyo biriktiruvi','barcode → order_id + canonical_apparatus_id','mini_raw_material_assignments, assignment payload','Jismoniy harakatdan mustaqil. Link va owner snapshots.','rawtype rawsave rawmove rawapi','Biriktirish → optional transfer yoki unlink. Foydalanilgan link settlementdan keyin ham saqlanadi.','material order session placement link_request')
sts('allocation',"""none Barcodega link yo‘q.|rawsave|absence
linked Assignment mavjud. Bir stock uchun scope bitta.""")
facet('allocation','ready','linked','material_scan_required va assignments_satisfied hamda scan_satisfied','Start scan qismi tayyor. PG stock va scope yana tekshiriladi.','rawreq rawstart rawpg','qgroups qmaterial')
facet('allocation','shortage','linked','Slotlar to‘lmagan yoki staged va scanned bir xil emas (StateAll)','Start/zarur Resume rad.','rawstart rawreq','qgroups qoptional')
facet('allocation','other_owner','linked','assigned_by_role=material_taminotchi','Eventdagi owner va joriy actor ajratiladi.','rawevent rawsave')
action('allocation','assign','none>linked linked>D','QR ni buyurtmaga bog‘lash','rawassign','Yagona mos variant yoki so‘rovda tanlangan target.','massign','raworg rawsave rawapi rawsize','INSERT, stock status o‘zgarmaydi.','material order',add='Assignment va event',hist='Tayinlagan rol/ref va item.',back='Ishga olinishidan oldin unlink.',flow='raw_assign',deny='Boshqa yoki shu orderga avval bog‘langan barcode rad.',replay='Oddiy POST takrori AlreadyAssigned.')
action('allocation','unlink','linked>none none>D','Bog‘lanishni yechish','rawassign','Order + barcode.','munlink','rawintake rawsave rawapi','Assignment o‘chiriladi, stock ko‘chmaydi.','material',delete='Assignment',hist='Stock bo‘lsa unlink audit yo‘li.',flow='raw_assign',deny='AssignmentNotFound.',reverse=True,back='Yangi assignment mumkin, avvalgi event o‘chmaydi.')
action('allocation','transfer','linked>linked','Bosma ish bilan targetni almashtirish','mgr','Tegishli ko‘chuvchi assignmentlar.','mtrans','rawmove transfer','Assignment canonical ID va payload yangi targetga.','session apparatus material',upd='Matching assignments',hist='Eski va yangi apparat ID lar bilan transfer.',back='Faqat yangi qonuniy transfer.',other='-',flow='transfer')
action('allocation','settle_unused','linked>none','Yakunida ishlatilmagan materialni uzish','derived','Available yoki on_paddon.','msettle','rawsettle rawend rawexec rawapprove','Ishlatilmagan link o‘chadi, barcode, status, joy va qty saqlanadi.','material session',delete='Ishlatilmagan assignment',hist='Unlink, unused_raw_material_unlinks dalili.',flow='queue decision',other='-',reverse=True,back='Reopen avtomatik qayta bog‘lamaydi.')
action('allocation','worker','none>linked linked>=','Bevosita tanlash yoki ayni worker retry','mworker','Birinchi urinishda barqaror stock, takrorda order, apparat, actor role/ref aynan bir xil.','mworker','rawwork rawworkdb mreqapi','Yangi assignment, in_progress yoki paused bo‘lsa shu tranzaksiyada qabul ham. Eski bir xil link uchun yangi qabul yo‘q.','material session',add='Yangi bo‘lsa assignment/event',side='Live notification. Existing uchun in_use joriy statusdan.',flow='worker_material',back='Bo‘sh bo‘lsa unlink.',replay='Existing link branch placement va stock snapshot solishtirishdan oldin.')
action('allocation','approval','none>linked linked>D','Material so‘rovi approve','mmover','Approved subset ichidagi bitta barcode.','mdecide massign','mreqpg mreqapi rawsave','Bir requestdagi tanlangan linklar bitta tranzaksiyada.','material link_request',add='Assignment, event',flow='material_request',deny='Avval bog‘langan stock joriy nomzod bo‘lmaydi, pending so‘rov eskiradi.',back='So‘rov statusi o‘zgarmay alohida unlink.')
ent('link_request','Material ulash so‘rovi','request_id, order + apparatus + requester_ref + mover_ref','mini_material_link_requests, revision + payload, chat kartalari','Aparatchi tanlovi har bir mover uchun alohida.','mreqddl mreqpg mreqapi','Create pending → approve, reject/cancel, stale yoki expired. Qaytadan yangi ID.','allocation material placement')
sts('link_request',"""none Ushbu ID yo‘q.|mreqpg|absence
pending status=pending va kandidat snapshot.
approved status=approved va selected_barcodes.|mreqpg|stored|IMPLEMENTED|Qaror yakuniy.
cancelled status=cancelled. Reject ham, worker cancel ham shu.|mreqpg|stored|IMPLEMENTED|Qaror yakuniy.
stale status=stale va sabab. Yangi tanlov kerak.|mreqpg|stored|IMPLEMENTED|Eski snapshot yopiq.
expired status=expired. now ≥ requested_at + 1800 s tekshirilganda.|mreqapi mreqpg|stored|IMPLEMENTED|Eski so‘rov yopiq.""")
action('link_request','ask','none>pending pending>=','Tanlov yuborish','mworker','Bir nechta moverda bir nechta mustaqil commit. Pending qayta topilsa reconcile dan so‘ng hali tirik bo‘lishi kerak.','mlink','mreqapi mreqpg','Advisory lock bilan yangi yozuv yoki mavjudini qaytarish.','allocation',add='Faqat yangi request',hist='event_sequence=1, deadline, requester va candidates.',side='Chatga yetkazish alohida.',flow='material_request',other='-',back='Requester cancel.',replay='Ayni to‘rtlik uchun pending bo‘lsa tanlov boshqacha bo‘lsa ham mavjud request.')
for a,dest,reason,scope,gate in [('approve','approved','Subset tanlandi.','mmover','mdecide'),('reject','cancelled','Ta’minotchi yoki boshqaruvchi rad etdi.','mmover','mdecide'),('cancel','cancelled','Aynan requester voz kechdi.','mworker','mlink')]:
    action('link_request',a,'pending>'+dest+' approved,cancelled,stale,expired>= none>D',a,scope,reason+' Yakuniyga qayta so‘rov faqat joriy statusni o‘qiydi.','request_owner' if a=='cancel' else gate,'mreqpg mreqapi','Pending bo‘lsa finish va revision, qolgan holatda ack.','allocation material',add='Faqat pending approve uchun assignmentlar' if a=='approve' else '',upd='Yangi qaror bo‘lsa request',hist='decided_by va sabab, chat kartasining yangilanishi.',other='-',flow='material_request',reverse=a=='cancel',deny='ID topilmadi.',replay='Tugaganiga yangi qaror yozilmaydi.',owner='Aynan requester_ref' if a=='cancel' else '',machine='Cancel da assignment qayta tekshirilmaydi.' if a=='cancel' else '',material='Request ID.' if a=='cancel' else '')
guard('request_owner','Aparatchi va requester_ref teng, HTTP outer capability. Yangi worker_scope qayta talab qilinmaydi.','mreqapi mreqpg','Forbidden.','mperm')
for name,dest,why in [('outdated','stale','Map, control, bitta nomzod yoki prepare yaroqsiz.'),('timeout','expired','Snapshot hali mos va muddat tugagan.')]:
    action('link_request',name,'pending>'+dest,'Reconcile yoki invalidate','derived',why,'mcheck','mreqpg mreqapi','Pending yopiladi.','material allocation',upd='Status, payload, revision',hist='Sabab va sana',flow='material_request',side='GET ham reconcile chaqiradi.',other='-')
ent('usage','Material sarfi va kompensatsiya','barcode + order + canonical apparatus va ledger eventlar zanjiri','mini_raw_material_events, immutable event_id, idempotency_key, correlation_id','Bu yerda oddiy order sarfi. Split, astatka va tayyorlov chiqimi alohida. Hisoblanadigan holat oxirgi tegishli amal bo‘yicha.','rawevent rawrecover rawre csex','Usage 0 → sarf −qty → reversal +qty → keyingi sarf. Tegilmagan claimdan cancellation 0.','material session allocation')
sts('usage',"""idle Joriy claim yo‘q, yangi sikl.
started usage_started, in_use. Sarf hali yozilmagan.
cancelled usage_cancelled, start bekor qilingan. Oldingi harakat saqlanadi.
posted consumption_posted va reversed_event_id orqali bekor qilinmagan.
reversed consumption_reversed asl postga bog‘langan. Stock yana in_use.""",kind='derived')
action('material','edit','available>= missing>-','Stockni tuzatish','rawedit','Musbat qty, yaroqli item.','mdelete','rawedit raweditpg','Barcode va ID o‘zgarmaydi.','allocation',upd='Stock va mos receipt',hist='Correction auditi',other='D',deny='Faqat available erkin stock.',flow='raw_stock',back='Yangi correction mumkin.')
action('material','delete','available>deleted missing>-','Stockni chiqarmasdan yashirish','rawedit','Ombori va joylashuvi mos.','mdelete','rawedit raweditpg','Soft delete, ID va barcode bandligicha.','allocation',upd='Stock status, reserved_order_id va payload',hist='Deletion auditi.',other='D',deny='Allaqachon deleted bo‘lsa not_found, boshqa band holatda locked.',flow='raw_stock')
action('material','assign','available>=','Yangi assignment','rawassign','Stock erkin, assignment yo‘q.','massign','rawsave rawapi','Stockni available holatda qoldiradi.','allocation',add='Assignment, raw_event',other='D',deny='PG available stockni va mavjudligini talab qiladi.',flow='raw_assign',back='Unlink.')
for a,trigger,scope,flowkey,gate,src,pre in [
 ('claim','Start yoki material qayta so‘raladigan Resume','queue','queue','mscan mclaim','rawexec rawstart rawpg rawevent','Haqiqiy scan va yangi claim. Oldingi in_use faqat mos order uchun, PG darajasida.'),
 ('extra','Faol ishga qo‘shimcha intake','queue','material_intake','mintake mclaim','rawintake raworg rawpg rawworkdb','Assigned va staging tekshirilgan.'),
 ('worker','Aparatchining faol ish uchun bevosita qabul qilishi','mworker','worker_material','mworker mclaim','rawwork rawworkdb rawpg','Yangi link, in_progress yoki paused. Pending/preflight faqat assignment.')]:
    action('material',a,'available>in_use'+(' in_use>=' if a=='claim' else ''),trigger,scope,pre,gate,src,'Status, reserved_order_id va in_use_order_id yangilanadi. qty saqlanadi.','session allocation usage',add='usage_started, assignment ham worker yo‘lida' if a=='worker' else 'usage_started',upd='Stock va tegishli session resurslari',hist='delta 0, actor va owner. Queue event bo‘lsa idempotency shu eventga bog‘liq.',side='Yangi aktivatsiyada lamination input roll bog‘lanadi.',flow=flowkey,other='D',deny='Yangi claim uchun stock yo‘q, yaroqsiz yoki band. Worker transport retry mavjud linkni qaytarishi mumkin.',back='Faqat checkpointdagi yangi Start claimni Cancel Start yechadi. Qo‘shimcha intake bu kafolatga ega emas.')
action('usage','begin','idle,cancelled>started started>=','Yangi foydalanish','derived','Worker intake yoki queue event. in_use qayta kuzatilsa eski binding almashtirilmaydi.','mclaim','rawpg rawevent rawworkdb','Stock ishga olinadi.','session material',add='usage_started, delta 0',hist='Queue event ID kalitda. Avvalgi bekor qilingan urinish tarixda.',flow='queue material_intake worker_material',back='Usage Cancel faqat untouched Start.',other='-')
for e,mapping in [('material','in_use>available consumed>D'),('usage','started>cancelled posted,reversed>D')]:
    action(e,'cancel',mapping,'Cancel Start yoki oxirgi ishlatilmagan WIP return','worker','Stockning yangi claimi, qaytariladigan Start guvohi va mos after nusxa.','cs_undo','csc csex scdb','Oldingi stock snapshoti tiklanadi. Assignment saqlanadi.','material session scan allocation' if e=='usage' else 'usage session scan allocation',add='usage_cancelled',upd='status, reservation, payload va session resurslari',hist='delta 0, asl Start va usage_started qoladi.',reverse=True,flow='cs return_scan',other='-',deny='Sarf, reversal yoki ishlov berishdan keyin asl untouched Start yo‘q.',back='Yangi Start mumkin, qayta sarf uchun alohida kalit.')
for e,mapping in [('material','in_use,consumed>consumed available,on_paddon>= reserved,deleted,missing>D'),('usage','started,reversed>posted posted>=')]:
    action(e,'settle',mapping,'Yakuniy ish hisoboti yoki approve','derived','Used va unused tarmoqlari. Oldingi consumed faqat o‘z buyurtmasida.','msettle','rawsettle rawpg rawend rawexec rawapprove rawrecover','Used uchun consumed_order_id va status. Unused uchun faqat unlink.','material allocation session' if e=='usage' else 'usage allocation session',add='Used uchun consumption_posted, unused uchun unlink hodisasi',upd='Used stock. qty o‘zgarmaydi.',delete='Faqat unused assignment',hist='−qty, takroriy kalit ON CONFLICT DO NOTHING. Reversal bo‘lsa recovery kalit.',flow='queue decision',other='-',deny='Assigned stock yetishmasa yoki yaroqsiz holatda bo‘lsa rad.',back='Reopen qoidasi bo‘yicha kompensatsiya. Unlink qaytmaydi.')
for e,mapping in [('material','consumed>in_use in_use>='),('usage','posted>reversed')]:
    action(e,'reopen',mapping,'Reopen, xomashyo chiqarilmagan','queue','Qaytarishga yaroqli, manba nusxasi va ledger mos. Oldindan in_use da compensation yo‘q.','re_resource mreverse','rawre reexec rawrecover','O‘sha stock in_use. consumed_order_id olib tashlanadi.','material session' if e=='usage' else 'usage session',add='consumption_reversed faqat consumed uchun',upd='Stock payload va status',hist='−original_delta, reversed_event_id, original owner, target token.',side='Fizik child yoki yangi stock yaratmaydi.',flow='reopen',reverse=True,other='-',back='Reclose yoki yangi yakun sarfni qayta yozadi.')
action('material','reopen_released','consumed>=','Laminatsiya reopened, plyonka qaytarilgan yoki qolmagan','queue','Remainder bor yoki recorded raw va film soni yo‘q/≤0 yoki raw_released flag.','re_resource','rawre reexec','Eski stock consumed qoladi.','session usage',upd='Yangi session resursidan chiqariladi',hist='Reversal yo‘q.',flow='reopen',side='Resume oddiy material talabiga qaytadi.',reverse=True,other='-')
for e,mapping in [('material','in_use>consumed'),('usage','reversed>posted')]:
    action(e,'reclose',mapping,'Davom ettirmasdan qayta yopish','queue','Asl stock consumed, hozir in_use, mos reversal, yangi remainder yo‘q.','re_close','rawrc reclose','Oldingi sarf holatini qayta o‘rnatadi.','session material' if e=='usage' else 'session usage',add='consumption_posted',upd='Stock consumed',hist='Kalit token + stock_id, owner reversal dan, source_session_id dalili.',flow='reclose',reverse=True,other='-',back='Yangi preview bilan qoidalar bo‘yicha yana ochish.')

rows[tid('allocation','linked','unlink')]['updated']='on_paddon va reservation shu orderniki bo‘lsa reservation va in_use_order_id tozalanadi.'
rows[tid('link_request','pending','cancel')]['precondition']='Pendingni requester bekor qiladi. HTTP avval reconcile bajaradi.'
for a in ['cancel','reject','approve']:
    for st in ['approved','cancelled','expired','stale']:
        r=rows[tid('link_request',st,a)]
        for f in ('created','updated','history','deleted','side_effects'):r[f]='—'
        r['database']='Joriy yakuniy holat o‘qiladi. Yangi qaror yozilmaydi.'
        r['precondition']='Ayni ID, amal uchun vakolat. Oldingi qaror ustun.'
        r['guards']=gs('request_owner' if a=='cancel' else 'mdecide_ack')
guard('mdecide_ack','can_decide va RawMaterialAssign. Yakuniy holat yangi selection validatsiyasidan avval javob bo‘ladi.','mreqapi mreqpg',tests='mreq')
cover('material.available.edit',vag='mfix')
cover('material.available.delete',vang='mdelete')
cover('allocation.none.assign material.available.assign',va='maflow mabatch mparent',gn='mano mprint mlam',g='mfree qassign mafree')
cover('allocation.linked.unlink',var='munlink',ang='mlock')
cover('allocation.none.worker material.available.worker',vngxs='mwork')
cover('allocation.linked.worker',vd='mwork')
cover('allocation.none.approval link_request.pending.approve',vxsg='mreq')
cover('link_request.none.ask link_request.pending.reject link_request.approved.reject link_request.pending.outdated',vs='mreq')
cover('link_request.pending.approve',g='mperm')
cover('link_request.pending.timeout',g='mreq')
cover('link_request.none.ask',ng='mempty',g='mselect mperm')
cover('material.available.claim',vaxs='maflow',vsxh='csraw',ng='mother mrollback qoptional')
cover('material.available.extra',vasx='maflow',g='qextra')
cover('material.in_use.cancel usage.started.cancel usage.idle.begin',vshrx='csraw')
cover('material.in_use.settle material.available.settle allocation.linked.settle_unused usage.started.settle',vxh='msettle')
cover('material.in_use.settle',vasx='maflow')
cover('material.consumed.reopen usage.posted.reopen',vsrhx='reraw')
cover('material.consumed.reopen_released',vrx='refilm')
pair('csraw','material.available.claim material.in_use.cancel material.available.claim')
pair('csraw','usage.idle.begin usage.started.cancel')
pair('maflow','material.available.assign material.available.claim material.in_use.settle')
pair('mreq','link_request.none.ask link_request.pending.approve link_request.approved.reject')
pair('mreq','link_request.none.ask link_request.pending.reject')
pair('mreq','link_request.none.ask link_request.pending.outdated')
scenario('18','Start → Material consumption → Cancel Start',s0+'usage.idle.begin usage.started.cancel session.active.cancel_start','Start bilan usage_started delta=0. Ish yoki yangi hodisa bo‘lmasa owner qaytaradi. Haqiqiy sarf bo‘lsa SEQ-18B.','Stock ID, qiymat, reservation, payload qaytadi. Oldingi Start va yangi usage_cancelled auditi qoladi.','Qayta Start va shu materialga yangi event.','rawpg rawevent csc csex','csraw','Test PG commitni quradi. Mobil skaner sinovdan o‘tmagan.',True,True)
scenario('18b','Start → consumption_posted → Cancel Start',s0+'usage.idle.begin usage.started.settle usage.posted.cancel','Oddiy post alohida erkin operator buyrug‘i sifatida topilmadi. Hisobot bilan sarf yozilgach Start guvohi eskiradi, cancel rad.','Sarf va natijalar saqlanadi, yarim restore yo‘q.','Yaroqli Reopen yoki jismoniy qaytarish yo‘li alohida.','rawexec rawpg csex rawsettle','','Postdan keyin ayni eski token bilan urinish testi kerak.',False,True,'csbad csraw')
scenario('19','Start → Material consumption → Finish → Reopen',s0+'usage.idle.begin session.active.complete usage.started.settle session.completed.reopen usage.posted.reopen','Skan bilan yangi claim. Haqiqiy sarf Finishdagi stage hisobotida. Reopen da tegishli original post qaytariladi. Film qolmagan yoki astatka bilan chiqqan bo‘lsa source consumed qoladi.','Original session va post, barcode va qty saqlanadi. Reversal alohida.','Reclose yoki resursli Resume, keyingi Finish yangi recovery kalit bilan.','rawexec rawsettle rawre reexec rawrecover','','Boshlanishidan oxirigacha bitta test yo‘q. TEST-RERAW postni fixtureda yaratadi.',True,True,'maflow reraw refilm')
scenario('link_stale','So‘rov → bittasi joy almashtiradi → qayta o‘qish','link_request.none.ask link_request.pending.outdated','Hatto eski to‘plamdagi bitta o‘zgargan nomzod requestni eskirtiradi.','Eski card revision yangilanadi, assignment o‘z-o‘zidan yaratilmaydi.','Yangi tanlov bilan yangi request.','mreqpg mreqapi','mreq','',False,True)
inv('raw_balance','Tegishli order uchun received=consumed+remaining. Qoldiq ≥0. Stock qty va hisobdagi qolgan miqdor boshqa maydonlar.','material usage allocation','material.*.claim material.*.settle material.*.extra material.*.reopen','Assignment response hisoblash, bir xil reservation, qty musbat.','Begona order yoki balansda oldindan qaytarilgan stock holatini faqat qty orqali o‘qish.','rawintake rawpg rawre','mqty maflow','Reopen dan keyin GET projection va event yig‘indisi birga.')
inv('raw_post','Yangi foydalanish miqdorni kamaytirmaydi. Bitta qaytarilmagan sarf uchun bir marta manfiy delta, unga ko‘pi bilan bitta musbat reversal.','usage material session','usage.*.begin usage.*.settle usage.*.cancel usage.*.reopen usage.*.reclose','Event kalitlari + reversal reference + recovery + stock rowcount.','Qayta Reclose bilan oddiy Finishni aralashtirib bir necha davra.','rawpg rawrecover rawrc reexec rawevent','csraw mkey mzero reraw','Uch marta Reopen, bir Reclose, ikki normal Finish, ledger summa −qty.')
inv('raw_slots','Group minimumlarida bitta assignment bir necha slot o‘rnini bosa olmaydi. StateAll da staged to‘plam to‘liq.','allocation material session','material.*.claim queue.pending.start','Bipartite matching va barcode normalization.','Placement o‘zgarganda eski mobile ro‘yxati.','rawreq rawrule rawstart','mdiff mborrow qgroups qoptional qmaterial','Ikki guruhga mos bitta QR va aralash case dublni HTTPda sinash.')
inv('raw_link','Pending so‘rovdagi tanlovdan tashqari barcode ulanmaydi. Joylashuv yoki stock almashsa eski tanlov eskiradi.','link_request allocation placement','link_request.pending.approve link_request.pending.outdated','Nomzod tanlovi, FOR UPDATE va reconcile.','Bir necha mover alohida commit. Ikkinchisida xato bo‘lsa birinchisi qolishi mumkin.','mreqapi mreqpg','mreq mselect mempty','Ikki moverga create, ikkinchi commitda xato va yangi tanlov bilan retry.')
rev('material','Start in_use, Finishda foydalanilganiga −qty.','Untouched cancel delta 0. Reopen bir xil IDda in_use va kompensatsiya.','Dastlabki ledger, owner, eski used assignment saqlanadi. Unused assignment o‘zi qaytmaydi.','Boshqa event yoki qty o‘zgarsa cancel rad. Astatka child ustidan eski ota qayta ochilmaydi.','Keyingi Startda yangi usage event. Reclose token bo‘yicha alohida post.', 'csc csex rawre reexec rawrc rawrecover','csraw reraw refilm')
rev('material_assignment','Assignment orderga band qiladi, status available qolishi mumkin.','DELETE foydalanilmaganini bo‘shatadi.','Stock ID, placement va oldingi audit. Approved requestni qayta ochmaydi.','in_use yoki consumed bo‘lsa rad. on_paddon bo‘lsa mos reservation yechiladi.','Qayta DELETE not_found, yangi assignment alohida.','rawsave rawapi rawintake mreqpg','munlink mlock')
link('allocation','material','Assign yoki unlink','Scope o‘zgaradi. Yangi assignment PGda available statusni saqlaydi.','rawsave rawintake','maflow munlink')
link('material','session','Qo‘shimcha material','PG receive mavjud ochiq running QR resurslari ro‘yxatini boyitadi. Re-pause fingerprint ta’sirlanishi mumkin.','rawworkdb rptrig','mwork rpnegative')
link('usage','material','Post yoki reversal','Status va ledger parallel, ID va stock.qty saqlanadi.','rawpg rawsettle rawre reexec','reraw msettle')
link('placement','link_request','Relocation','Version nomuvofiqligi GET yoki qarorda stale.','mreqpg','mreq')
link('link_request','allocation','Approve','Requestdagi tanlangan qism atomic bog‘lanadi.','mreqpg mreqapi','mreq')
link('session','usage','Cancel yoki Reopen','usage_cancelled va consumption_reversed bir-biridan farq qiladi.','csex reexec','csraw reraw')
spec('usage_cycle','qty=11, o‘sha orderga assigned va staged rulon.','Start, Finish, Reopen, Reclose, Reopen, Resume, Finish va yana Reopen.','Bitta stock. Har sarf uchun bitta reversal. Oxirida summa 0 va in_use, asl post hamda egasi o‘zgarmagan.','usage.started.settle usage.posted.reopen usage.reversed.reclose usage.reversed.settle','rawrecover rawrc rawpg reexec','P0')
spec('usage_cancel','Yangi Start checkpointi va undan keyin haqiqiy consumption_posted.','Aynan eski cancel tokeni yuboriladi.','Rad. Stock, WIP, session, output va ledger qisman qaytarilmaydi.','usage.posted.cancel material.consumed.cancel','csc csex rawsettle','P0')
spec('mreq_dupe','Order, requester, apparat va mover bir xil. R1 pending, R2 ham yaroqli.','R2 ni tanlab yana create.','Joriy kod R1 requestini qaytaradi. UI qaysi QR yuborilganini aniq ko‘rsatishini tekshirish.','link_request.pending.ask','mreqpg mreqapi')
anomaly('req_dedupe','ambiguous','Bir moverga yangi tanlov bilan yana yuborish.','Dedupe tuple da barcode yo‘q. Eski valid pending saqlanadi.','Eski requestni bekor qilish yoki qaroridan keyin yangi request.','mreqpg mreqapi')
question('req_dedupe','Ochiq so‘rovga shu moverning yangi rulonini qo‘shish kerakmi yoki eski tanlov qaytishi kerakmi?','Hozir ikkinchi to‘plam pendingga kirmaydi.','mreqpg mreqapi')
