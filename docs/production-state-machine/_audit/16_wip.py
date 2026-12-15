ref('wlookup','s:service_progress_parts/progress_batch_for_qr',(2,29),(34,56),(66,103),(162,213),(245,320))
ref('wroute','c:wip_route','normalized_route_batch','actionable_wip','resolve_wip_input_route_projected',(120,166),(188,212),(245,287),'validate_map_wip_routes')
ref('wclaim','p:stage_execution_parts/validate_wip_route_claim_tx',(1,54),(96,152),'claim_preserves_source','validate_claim_session')
ref('wflow','s:progress_status','is_layer_remainder','is_finished_goods_output','has_consistent_action_status','flow_status_for_batch')
ref('wddl','g:138',5,12,'~CREATE FUNCTION mini_progress_batch_adjust_lifecycle_totals','~CREATE TRIGGER mini_progress_batch_lifecycle_projection')
ref('wupd','s:service_progress_support_parts/progress_batch_payload','wip_batch_in_use','wip_batch_worker_handoff','wip_batch_claimed_after_handoff','wip_batch_removed_from_apparatus','wip_batch_processed')
ref('wrepair','s:service_progress_support_parts/progress_batch_payload','wip_batch_was_consumed_by_producer','restore_self_consumed_wip','normalize_self_consumed_wip_history','restore_misbound_output_wip')
ref('wread','c:wip/service','progress_qr_report',(77,119),'wip_progress_batches',(304,330))
ref('wline','c:wip/qr_lineage','session_input_ids','batch_lineage','session_resources','scope_session_payload')
ref('whttp','h:wip','require_wip_order_read_scope','production_map_wip_batches',(182,207))
ref('ww','c:wip/warehouse','snapshot_token','receipt','receive_blocked_reason',(135,183),(196,238))
ref('wwdb','p:warehouse_wip','load_tx','commit',(110,128))
ref('wwapi','h:warehouse_qr','authorize_warehouse_scan','check_receipt_scope','werka_qr_preview','werka_wip_receive')
ref('fg','c:wip/service',(187,255))
ref('fgdb','p:progress/helpers_parts/store_finished_goods_batch_tx',(1,50))
ref('fgapi','h:wip','production_map_finished_goods_receive','assigned_finished_goods_warehouse')
ref('fgrule','q:support','finished_goods_qty_uom','finished_goods_stock_entry','mark_finished_goods_batch_received')
ref('wwroute','r:core',(38,39))
ref('fgroute','r:admin_route_parts/production',(291,292))
group('c:wip_route_tests',"""wbranch 46 Aniq to‘g‘ri manzil saqlanadi.
wambig 85 Ikkita bevosita stage noaniq.
wcanonical 95 Nom va operation ID o‘rniga ishlamaydi.
wdirty 120 Iflos waiting, in_use yoki processed yo‘li qayta yozilmaydi.
wedit 154 Xavfsiz edit va orphan guard.
wpin 187 Yangi peer eski bandlikni tortmaydi.
wactive 290 Legacy linkage actual consumerini himoyalaydi.""")
group('p:wip_route_tests',"""wparallel 565 Parallel muqobil claim va receipt xavfsiz.
wlocked 634 Map save va buzuvchi edit.
wverify 814 Stale witness, qisman yozuv yo‘q.
wstalepg 1030 Claim map qulfini kutadi va eski previewni rad etadi.""",'postgres')
group('c:tests/service_flow_map_extension',"""wext 40 Qo‘shilgan laminatsiya eski detached batchni bir marta oladi.
wused 85 Ishlatilgan va explicit roll rad.
wmiss 108 Yo‘q source taxmin qilinmaydi.
wall 120 Avvalgi barcha rulonlar ishlanishi kutiladi.""",'memory')
group('c:tests/service_flow',"""wrecover 3903 Complete eski input-output xatoni tiklaydi.
wself 4566 Producer o‘zi ishlatgan legacy QRni tiklash, keyingi Start.
wloc 4691 Yetishmagan location va apparat xaritadan.""",'memory')
group('t:warehouse_qr',"""wwblock 164 Snapshot nojoiz holatlarni bloklaydi.
wwsafe 204 Preview o‘qiydi, ayni snapshot va ombor takrorini tan oladi.
wwstale 313 Ikki QR va correctiondan keyingi eski token rad.
wwrace 357 Ikki servis, bir receipt.""",'memory')
tst('wwapi','t:warehouse_qr',393,'Preview mutatsiyasiz, faqat ruxsatli receipt.','http')
tst('fgapi','e:src/http/admin_route_tests/queue_progress/laminatsiya',672,'Free WIPni faqat assigned ombor qabul qiladi.','http')
role('warehouse','Werka, qabul chegarasi','WerkaAccess va HTTP Werka, servis werka yoki omborchi','Assigned warehouse, QR endpointda oldingi receipt ham scope ichida','Batch ishlab chiqargan apparat. QR snapshot uchun active.','Final yaroqli waiting batch.','wwapi fgapi ww fg')
guard('wroute','Bir order, aniq manba stage, yagona mos keyingi guruh va haqiqiy apparat. Waiting, used_by/processed_by bo‘sh, action fizik output. PG yangi claimda map fingerprint, batch, source va pin qayta tekshiriladi.','wroute wlookup wclaim','NotAccepted, InUse, AlreadyUsed yoki WipRoute* xatosi.','rtcut rtowner rtrace wambig wdirty wparallel wverify wstalepg')
guard('wqr','Kirim QR talab qilinadigan yo‘lda QR bo‘sh emas. Qo‘shimcha ID yuborilsa ikkalasi bir batch. Generic progress_batch_for_qr uchun ID yetishi mumkin.','wlookup start','ProgressQrRequired yoki ProgressBatchNotFound.','qwrong qonly rtid')
guard('wrecover','Resumable producer o‘zi processed qilgan eski batch, boshqa consumer emas, layer_remainder_operation_id yo‘q.','wrepair wlookup','Mos kelmasa statusni o‘zgartirmaydi.','wself')
guard('ww','Assigned ombor, unique QR, paddon yoki paddon item emas, active order va uskuna, toza waiting, current=producer, location, final stage va metrika. Aynan ID va snapshot hash PGda tekshiriladi.','ww wwapi wwdb','WarehouseWipConflict yoki access rad.','wwblock wwsafe wwstale wwrace')
guard('fg','Assigned ombor, final stage, waiting, mos action/status, next bo‘sh, layer remainder yoki peremotka emas, item va musbat qty. Avval kg, so‘ng metr, oxiri produced_qty va uom.','fg wflow fgrule fgdb fgapi','ProgressBatchNotAccepted yoki invalid.','qgoods qgoods2 fgapi')
ent('wip','Ishlab chiqarilgan yarim tayyor rulon va tayyor mahsulotgacha bo‘lgan yo‘l','progress batch ID + QR, route binding','mini_progress_batches.wip_status, current/next, used_by, processed_by','Fizik egalik. Producer holati uchun output, ochilish kirimi uchun opening, tugallanmagan uskunadagi rulon uchun roll.','bstat wipcheck wroute wflow wddl','Waiting → in_use → processed, yoki final waiting → omborda processed. Rezka peremotka alohida. Harakat guardi WIP listidan mustaqil.','output session run_input scan opening order stage paddon stock')
sts('wip',"""absent Rulon yozilmagan.|outrecord|absence
waiting wip_status=waiting. Hali bo‘sh ekanini used_by, processed_by va route tasdiqlashi lozim.|wroute wflow
in_use wip_status=in_use. Claim egasi yoki Reopen rezervi.|wupd reclaim
processed wip_status=processed. Splice, haqiqiy sarf, warehouse yoki remainder manbasi bo‘lishi mumkin.|wupd sccons wflow
peremotka wip_status=peremotka va sabab. Oddiy finished goods emas.|wipcheck frwrite wflow""")
for key,par,pred,impact,rf,ts in [
('free','waiting','next_apparatus bo‘sh, action/status mos, layer remainder emas','flow_status=free_wip. Ombor uchun yakuniy stage yana tekshiriladi.','wflow fg','qfinal qgoods2'),
('next','waiting','is_finished_goods_output=false','flow_status=waiting_next_stage. Keyingi yo‘lni isbotlamaydi.','wflow wroute','qclaim'),
('dirty','waiting','used_by yoki processed_by qiymati qolgan','actionable_wip=false. Waiting ro‘yxatidagi eski yozuvning o‘zi Start ruxsati emas.','wroute wread','wdirty'),
('pin','in_use processed waiting','payload.wip_route_binding aniq stage va consumerga ishora qiladi','Oddiy apparat tengligi occurrence tanlamaydi.','wroute wclaim','rtpin rtmerge wpin'),
('handoff','in_use','payload.worker_handoff=true','Boshqa xodim davom ettirishi yoki input yechilishi mumkin.','handoff wupd','qhand'),
('removed','waiting','roll_removed_from_apparatus=true va olib tashlash o‘lchovlari','Olib tashlangan joy va vaqt yozilgan, qayta olish route bilan.','wupd outresume','rtpin'),
('reserved','in_use','Reactivation tomonidan band qilingan oldingi rezka natijasi','Keyingi ish yoki Reclose bilan bo‘shashi mumkin.','reclaim reexec','reok reframe'),
('consumed','processed','processed_by_apparatus warehouse: bilan boshlanmaydi','flow_status=consumed_by_next_stage, scan iste’mol dalili alohida.','wflow sccons','rtmerge scanmerge'),
('stock','processed','processed_by_apparatus=warehouse:<ombor>','accepted_to_stock, stock_status=accepted, location=ombor.','wflow fgrule','qgoods wwsafe'),
('stale','processed waiting in_use','QR reportda processed yoki descendant_ids soni > 1','processed_by_next_stage yoki superseded_by_new_qr. Hisobot belgisining o‘zi warehouse yoki sarf guardi emas.','wread wline','lnsplit lnlegacy'),
('residual','waiting in_use processed','payload.origin=layer_remainder','Yangi inventar QR. Ikkinchi ishlab chiqarish faktiga qo‘shilmaydi.','wflow outcorr','rerem')]:
    facet('wip',key,par,pred,impact,rf,ts)
guard('rereserve','Rezka reactivation rezervlari. reclose_control borida turadi. Active yoki temporary, kirim va cycle o‘zgarmagan, shift ochiq bo‘lsa ham ushlanadi. Aksida in_use, egasi va reservation marker qayta tekshirilib bo‘shatiladi.','reclaim','ProgressBatchNotAccepted yoki rezerv ushlanadi.','reok reframe')
action('wip','produce','absent>waiting','Odatiy QR batch','queue','Yangi quantity va ID.','queue_output','frwrite outrecord outsql wddl','Waiting, current ishlab chiqaruvchi, next xaritadan.','session output queue stage',add='mini_progress_batches',upd='Lifecycle totals va route count',hist='parent, actor, physical interval va QR.',back='Outputni yo‘qotmaydigan amallargina.',flow='queue',other='-')
action('wip','rewind','absent>peremotka','Sababli qayta o‘rash','queue','Rezka individual karta.','frcycle','frwrite frames wipcheck','WIP status peremotka.','output frame paddon',add='QR va sabab, PEREMOTKA yorlig‘i',hist='Order number va karta.',flow='queue',other='-')
for a,what in [('lookup','Kirim QRni oldindan tekshirish'),('claim','Startda olish'),('merge','Merge orqali olish')]:
    extra=' join merge' if a=='merge' else ' queue_first' if a=='claim' else ''
    lookup=a=='lookup'
    action('wip',a,'waiting>'+('waiting' if lookup else 'in_use')+' absent,in_use,processed,peremotka>D',what,'queue','Yangi haqiqiy claim. Legacy normalizatsiya alohida.','wroute wqr queue_scope'+extra,'wlookup wroute wclaim start merge outapi qtx wupd','O‘qish. Saqlangan joy va owner o‘zgarmaydi.' if lookup else 'Manba va map guvohlari qayta tekshiriladi, fizik QR band.','session scan run_input queue stage',upd='' if lookup else 'batch.used_by, current, binding, run payload va queue',add='' if lookup else 'Progress event va mos receipt',hist='Preview hech narsa yozmaydi.' if lookup else 'Asl QR, next_stage_node_id va yangi consumer pin.',back='Mutatsiya yo‘q.' if lookup else 'Unused return'+(' yoki Cancel Start.' if a=='claim' else '.'),flow='lookup' if lookup else 'queue',deny='Oddiy kirim yangi waiting va toza bo‘lishi shart. Tashqi processed yoki topilmagan batch yaramaydi.',material='Tanlangan bevosita oldingi WIP.')
action('wip','hold','in_use>=','Pause, Detach, RollComplete yoki Temporary','queue','Asl kirim egasi shu session.','queue_scope','output tp wupd','Yangi output bo‘lsa ham kirim band.','session output scan',hist='Input ID va QR turadi.',flow='queue temporary',other='-')
action('wip','handoff','in_use>=','Laminatsiya topshirish','queue','Faol sessiyadagi input.','handoff','handoff wupd','in_use turadi, marker o‘rnatiladi.','session queue',upd='worker_handoff va vaqt',back='Resume yoki remove.',flow='queue',other='-')
action('wip','remove','in_use>waiting','Apparatdan yechish','queue','Oldin handoff bo‘lgan.','handoff','handoff wupd','Yechilgan location va metr, kg, bobina yoziladi.','session run_input',upd='current, used_by, payload, bobina_kg',hist='Asl QR va route.',back='Boshqa claim bo‘lmasa mos Resume.',flow='queue',reverse=True,other='-')
action('wip','remount','waiting,in_use>in_use','Handoff yoki removal ortidan Resume','queue','Tegishli flag va mos input saqlangan.','resume','outresume wupd wclaim','Handoff yoki removed flag tozalanadi.','session queue',upd='used_by, payload va vaqt',hist='Slot va ID saqlanadi.',flow='queue',other='-')
action('wip','resume_input','waiting>in_use','Laminatsiya bo‘shagan joyga Resume','queue','Kirim ajratilgan, mos remainder yoki yopilgan astatka.','resume wroute','rswork wclaim outresume','Kirimni oldingi session oladi.','session run_input scan',upd='Link va WIP binding',hist='Kirim ID, xarita va oldingi holat.',flow='queue',other='-')
for a,g,t,rf in [('finish','queue_output','Complete bilan ishlov','output wupd'),('splice','merge join','Merge dagi eski kirim','linkmer wupd')]:
    action('wip',a,'in_use>processed',t,'queue','Aynan shu run inputi.',g,rf+' qtx wclaim','processed_by va vaqt.','session run_input output scan',upd='batch, run link',hist='QR, used_by va processed_by.',back='Finishda cheklangan Reopen, spliceda unused return.',flow='queue',other='-')
action('wip','correct','waiting>= absent,in_use,processed,peremotka>D','Miqdor/izoh tahriri','correction','Mos owner va revision.','outcorr','outcorr corrsql outapi','WIP bandligi o‘zgarmaydi.','output frame journal mold',add='Correction audit',upd='revision va metrics',hist='Old/new va QR.',flow='correction',deny='Topilmadi yoki WIP waiting emas.')
action('wip','self_repair','processed>waiting','Eski producer self-consumptionni o‘qish','derived','Aynan eski noto‘g‘ri self-consumption.','wrecover','wrepair wlookup wread wroute','Normalizatsiya nusxada. Keyingi claim persist qilishi mumkin.','output queue',side='recovered_self_consumed_wip belgisi va waiting projection.',back='O‘qishning o‘zi DBni yozmaydi.',flow='lookup wip',reverse=True,other='-')
action('wip','repair','in_use>waiting','Legacy input va output chalkashligi','derived','Bog‘lanish xatosi shu run va parentdan tasdiqlangan, mos ishlov.','queue_cas','wlookup wrepair output','Output yana waiting, haqiqiy input moslashtiriladi.','session output run_input',upd='Recovery flaglari, current, usage maydonlari',hist='recovered_at, QR saqlanadi.',flow='queue',reverse=True,other='-')
for e in ('opening','wip'):
    action(e,'reopen','processed>in_use','Reopen avvalgi inputni oladi','worker','Qaytarilmagan va asl session tomonidan ishlatilgan kirim.','re_select re_resource','reprep reclaim linkre','Yangi run egasi yoziladi.','session run_input scan',upd='used_by, processed_by tozalanadi',hist='Avvalgi run completed va receipt alohida.',back='Ish boshlanmaganda Reclose.',flow='reopen',reverse=True,other='-')
    action(e,'reclose','in_use>processed','Reclose avvalgi kirimni tiklaydi','worker','Untouched continuation, kirim bo‘shatilmagan.','re_close','recsettle reclose','Asl egaga tegishli processed tiklanadi.','session run_input',upd='Kirim egasi va status',hist='Yangi run ham completed.',flow='reclose',reverse=True,other='-')
    action(e,'promote','processed>in_use','Qo‘shilgan kirim yechilganda oldingisini qaytarish','worker','Eng oxirgi qolgan link shu batch.','scan_undo lineage','scmount scdetach scop','Joriy sessionga avvalgi kirim qayta ulanadi.','scan run_input session',upd='processed_by tozalanadi, in_use',hist='QR, vaqt va oldingi outputlar qoladi.',flow='return_scan',reverse=True,other='-')
action('wip','reserve','waiting>in_use in_use,processed,peremotka>D','Reopen eski rezka outputini band qiladi','worker','Rezka complete yoki recorded output guruhi. Laminatsiya va pechat bu rezervga kirmaydi.','re_resource','reprep reclaim','Output sotilmaydi yoki o‘chirilmaydi. Rezerv marker yangi sessionga bog‘lanadi.','session output paddon',upd='used_by, current, _reactivation_reservation',hist='QR va original natija.',back='Reclose yoki ish chegarasi.',flow='reopen',other='-',deny='Free bo‘lmagan har bir coupled output guruhni to‘sadi.')
action('wip','release','in_use>waiting','Reactivation rezervini yechish','derived','Aynan reactivation bandligi.','rereserve','reclaim reclose','Marker olib tashlanadi, producer locationga qaytadi.','output session',upd='batch ownership, session reserved_outputs',hist='QR va qiymatlar saqlanadi.',flow='queue reclose rp',reverse=True,other='-')
action('wip','cancel','in_use>waiting','Cancel Start','worker','Foydalanilmagan input.','cs_undo','csc csex','Snapshotga qaytadi.','session queue scan',upd='WIP ownership, current location, payload',hist='ID va o‘lchovlar saqlanadi.',flow='cs',reverse=True,other='-')
action('wip','return','in_use,processed>waiting','Unused input return','worker','Processed faqat sarfsiz splice, boshqa manba ishlatilgan bo‘lishi mumkin.','scan_undo','csex csc sccons scop','Tanlangan batchning oldingi holati.','session queue scan run_input',upd='WIP, receipt va session',hist='QR, location, miqdor va lineage auditi.',flow='return_scan',reverse=True,other='-')
for a,g,rf,fl in [('receive','ww','ww wwapi wwdb wwroute','warehouse'),('direct','fg','fg fgapi fgroute','goods')]:
    action('wip',a,'waiting>processed absent,in_use,processed,peremotka>D','Yangi ombor kirimi '+('QR tasdiqi' if a=='receive' else 'finished-goods orqali'),'warehouse','Tayyor mahsulot. Yangi kirim, replay alohida.',g,rf+' fgrule fgdb wflow','warehouse marker va stock bitta tx.','stock order',add='finished:<batch_id> stock',upd='batch received_* va lifecycle',hist='Actor, receipt, QR, ishlab chiqarish vaqti.',side='warehouse_events va live',flow=fl,deny='Yangi qabul uchun faqat waiting va final.')
action('wip','retry_receipt','processed>=','QR receiptni qayta yuborish','warehouse','Mos receipt, warehouse va oldingi token aynan teng.','ww','ww wwapi','Mavjud receipt qaytadi.','stock',hist='Yangi stock yo‘q.',side='Handler warehouse update xabarini yana chiqaradi.',flow='warehouse',other='-')
ref('qrflags','h:progress_qr',(106,185))
ref('rollpg','p:progress/helpers_parts/put_order_progress_batch_tx',(175,186))
ref('rollsave','p:progress/helpers',(82,95))
inv('roll_slot','Yopiq sessiya yozilayotganda aktiv qisman rulon qolmasligi kerak.','session roll frame','roll.*.complete session.*.complete session.*.complete_more session.*.reclose','PG put_order_run_session_tx → validate_rezka_merge_payload.','Boshqa yakunlovchi yo‘l payloadni tozalamasa tx rad bo‘lishi mumkin.','rollpg rollsave linkroll','lnactive','Merge ortidan issue approval, oddiy Finish va Reclose da slotlarni alohida tekshirish.')
ent('stock','Tayyor mahsulotni omborga qabul qilish chegarasi','finished:<batch_id>','mini_finished_goods_stock.status, mini_progress_batches.processed_by_apparatus','Ombordagi keyingi savdo yoki jo‘natmalar audit doirasiga kirmaydi.','fgrule fgdb fgapi wwapi','Qabulgacha stock yo‘q. ID bilan available stock yaratiladi. QRlar bo‘yicha takrorni cheklash yo‘lga bog‘liq.','wip order paddon')
sts('stock',"""absent Joriy fizik batchdan qabul yozilmagan.|fgdb|absence
available stock.status=available va source_progress_batch_id bor.|fgrule fgdb|stored|IMPLEMENTED|scope""")
action('stock','preview','absent,available>=','Werka skan','warehouse','Rol, ombor doirasi va QR.','','wwapi ww wwdb','Snapshot yoki receipt, o‘qish.','wip',side='blocked_reason yoki snapshot_token',flow='warehouse')
for a,g,rf,fl in [('direct','fg','fg fgapi fgroute','goods'),('accept','ww','ww wwapi wwdb wwroute','warehouse')]:
    action('stock',a,'absent>available available>D','Yangi qabul '+fl,'warehouse','Yangi qabul, receipt retry alohida.',g,rf+' fgrule fgdb','waiting → processed bilan birga stock UPSERT.','wip order',add='mini_finished_goods_stock',upd='processed_by va lifecycle',hist='Actor, original QR va qty',side='Warehouse notification.',flow=fl,deny='Mavjud mos receiptga yangi qabul mumkin emas. PG waiting sharti.')
action('stock','replay','available>=','Tasdiqlangan tokenni takrorlash','warehouse','Aynan qabul qilingan token va warehouse.','ww','ww wwapi','O‘sha stock.','wip',hist='Oldingi receipt qaytadi.',flow='warehouse',other='-')
cover('wip.absent.produce',vx='qflow qclaim qfinal qchild')
cover('wip.absent.rewind',vax='cper')
cover('wip.waiting.lookup',vd='rtold',ng='rtmissing rtbranch')
cover('wip.waiting.claim',vsx='qclaim qalts rtcut rtmerge rtpin wext rtpeer',ng='qwrong qonly rtowner wverify wstalepg',dh='rtrace rtid wparallel')
cover('wip.in_use.claim',ng='rtrace rtused')
cover('wip.processed.claim',ng='rtused')
cover('wip.waiting.merge wip.in_use.splice session.active.merge queue.in_progress.merge',vsx='rtmerge lnlam lncold',nga='lnlam lncold')
cover('wip.in_use.hold',vxh='qsource qrez tmprezka')
cover('wip.in_use.handoff wip.in_use.remove wip.waiting.remount',vsxh='rtpin qhand')
cover('wip.in_use.remove',r='rtpin')
cover('wip.in_use.finish',vx='qchild qsource qmore rtold')
cover('wip.waiting.correct',vhd='qfix',ng='qfixbad qfix')
cover('wip.in_use.correct',n='qfixbad')
cover('wip.peremotka.correct',na='cper')
cover('wip.processed.self_repair',vrbx='wself')
cover('wip.in_use.repair',vrbx='wrecover')
cover('wip.processed.reopen wip.waiting.reserve wip.in_use.release',vrxh='reok',ng='reowned')
cover('wip.in_use.release',vs='reframe')
cover('wip.in_use.reclose',vrxh='rcok')
cover('opening.processed.reopen opening.in_use.reclose',vrxhs='reop')
cover('opening.processed.reopen',ng='reop')
cover('wip.in_use.cancel',vrxsh='csok cslabels')
cover('wip.in_use.return wip.processed.return',vrxsh='scanmerge')
cover('wip.processed.promote',vrxh='scanlater')
cover('wip.waiting.direct stock.absent.direct',vx='qgoods qgoods2',ag='fgapi')
cover('wip.waiting.receive stock.absent.accept',vxd='wwsafe wwrace',ng='wwblock wwstale',a='wwapi')
cover('wip.processed.retry_receipt stock.available.replay',vdh='wwsafe wwrace',ng='wwsafe')
cover('stock.absent.preview stock.available.preview',vd='wwsafe',a='wwapi')
pair('qsource','wip.waiting.claim wip.in_use.hold wip.in_use.finish')
pair('rtpin','wip.waiting.claim wip.in_use.handoff wip.in_use.remove wip.waiting.remount')
pair('rtmerge','wip.waiting.claim wip.in_use.splice')
pair('rtold','wip.waiting.lookup wip.waiting.lookup wip.waiting.claim wip.in_use.finish')
pair('wself','wip.processed.self_repair wip.waiting.claim')
pair('csok','wip.waiting.claim wip.in_use.cancel wip.waiting.claim')
pair('scanmerge','wip.waiting.claim wip.in_use.splice wip.processed.return')
pair('reop','opening.processed.reopen opening.in_use.reclose')
pair('reok','wip.waiting.reserve wip.in_use.release')
pair('wwsafe','wip.waiting.receive wip.processed.retry_receipt')
pair('wwsafe','stock.absent.preview stock.absent.preview stock.absent.accept stock.available.replay stock.available.preview')
pair('rtmerge','session.empty.start session.active.merge')
pair('rtmerge','queue.pending.start queue.in_progress.merge')
inv('wip','Yangi downstream Start va Merge bitta batchni ikki egaga bera olmaydi. Alternative peer boshqa QRni olishi mumkin.','wip output run_input session','wip.*.claim wip.*.merge wip.*.remount wip.*.resume_input wip.*.return wip.*.self_repair','Actionable, tanlangan occurrence, batch va map guvohi, TX lock.','Legacy recovery va qayta edit qilingan route oddiy ID tekshiruvidan murakkabroq.','wclaim wroute wlookup wrepair','rtrace rtpeer wparallel wstalepg wverify','Bir paytda remount, alternative Start va correction, uchta natijani qayta reload qilish.')
inv('stock','Yangi receipt final outputni processed qiladi va bittagina finished stock bilan bog‘laydi.','stock wip order','wip.*.receive wip.*.direct stock.*.accept stock.*.direct stock.*.replay','Waiting row lock, stock ID deterministik, yangi yo‘lda snapshot va receipt replay.','Ikki endpointning eligibility shartlari boshqa.','ww wwdb fg fgdb fgrule','qgoods wwsafe wwrace','Bir QRga direct, paddon va QR receipt parallel yozilganda stock va ledger mosligi.')
inv('route','Kirim uchun canonical stage occurrence saqlanadi, eski QR faqat aniq kelib chiqish va yagona mos logical targetda qayta yechiladi.','wip stage map session','wip.*.lookup wip.*.claim wip.*.merge wip.*.remount map.*.save','Map save route guard, binding va claim guvohi.','Legacy orphan, dublikat occurrence, tashqi writer.','wroute wclaim wlookup','rtold rtpin rtedit rtsource wambig wpin wlocked wactive','Parallel map extension va ikki turdagi receipt.')
link('wip','stage','Claim, Finish, yangi waiting','Pending/complete projectionda shu targetning hali olinmagan inputlari va upstream hisoblanadi.','wroute wddl qexec','wall qmore')
link('wip','order','Har batch INSERT/UPDATE/DELETE','Incremental projection free, next, in_use va warehouse processed hisobini yuritadi.','wddl outwip','qfinal qgoods2')
link('wip','stock','Final qabul','Stock ID fizik batch IDdan olinadi.','fgdb fgrule wwdb','wwsafe qgoods')
link('stock','wip','Receipt mavjud','Warehouse marker processed bo‘lsa, QR hisoboti is_stale beradi. stale_reason umumiy nom.','wread wflow fgrule')
link('opening','session','Reopen va Reclose','Asl opening intake mosligi kerak. Reclose oldingi processed_by_session_id ni tiklaydi.','reprep reclaim recsettle','reop')
scenario('rtpin','Kirim → handoff → apparatdan yechish → Resume','wip.waiting.claim wip.in_use.handoff wip.in_use.remove wip.waiting.remount','Pin saqlanadi. Ayni apparat boshqa occurrence da ham turgani marshrutni o‘zgartirmaydi.','Olib tashlash ma’lumotlari va eski QR.','Ulanish to‘g‘ri bo‘lsa Finish.','wclaim wupd handoff outresume','rtpin',loop=True,boundary=True)
scenario('ww','Scan preview → qabul → shu token bilan qabul','stock.absent.preview stock.absent.accept stock.available.replay','Tasdiqlangan QR va assigned warehouse mos. Boshqa snapshot yoki warehouse rad.','Bitta stock va receipt.','Receiptni ko‘rish, yangi Start rad.','ww wwdb wwapi','wwsafe',loop=True,boundary=True)
anomaly('peremotka','dead_end_candidate','Rezka peremotka QR waitingga qaytishi.','Oddiy Start, correction va stock qabul qilmaydi. Paddon operatsiyasi WIP statusini yechmasligi mumkin.','Tuzatilgach qayta kirish yoki yakun egadan aniqlansin.','wipcheck frwrite wflow outcorr wroute','cper','UNKNOWN')
anomaly('stale','ambiguous_read','Warehouse qabul qilgan QR stale_reason=processed_by_next_stage.','Barcha processed uchun shu sabab. flow_status orqali accepted_to_stock ajratiladi.','QR hisobotida processed_by va stock statusni ham o‘qish.','wread wflow fgrule')
finding('fg','P1','Paddonga ulangan final rulon uchun qabul shartlari bir xil emas','Erkin final batch paddon ichida. Xuddi shu Werka va assigned warehouse bilan ikki endpointni solishtirish.','QR snapshot paddon_code, order, active apparatus, joy va tokenni tekshiradi. Direct handler va stock tx bu tekshiruvlar to‘plamini takrorlamaydi. Ikkalasida waiting himoyasi bor.','Paddondagi QRni alohida olish siyosati UNKNOWN.','Komplekt ichida allaqachon omborga olingan batch qolishi mumkin. Haqiqiy PG zarari tasdiqlanmagan.','ww wwapi wwroute wwdb fg fgdb fgapi fgroute','wwblock fgapi')
finding('can_resume','P2','Lookup can_resume faqat producer statusidan chiqariladi','Paused batchni pastki bosqich egalladi, umumiy lookup orqali o‘qildi.','Unscoped lookup can_resume=true berishi mumkin. QR bilan Resume esa waiting talab qiladi. QRsiz producer davom etishi alohida.','Maydonning qamrovi uchun egadan izoh kerak.','Boolean yakka ruxsat deb ishlatilsa noto‘g‘ri tugma. UI tasdig‘i alohida.','qrflags bstat outresume resume','qused qdone')
question('fg','Paddonga kiritilgan yoki frozen buyurtmadagi tayyor rulonni eski endpointdan alohida qabul qilishga ruxsat bormi?','Ikki qabul usuli eligibility shartlarini turlicha bajaradi.','ww fg fgapi fgdb')
question('rewind','Peremotka fizik qayta ishlanganidan so‘ng eski QR qaysi hujjat orqali yopiladi?','U tayyor mahsulot va odatiy WIP guardlaridan o‘tmaydi.','wflow frwrite wroute')
spec('fg','Assigned Werka, final waiting va ochiq paddon ichidagi bitta QR. Har yo‘lga alohida nusxa.','QR token bilan va direct receive bilan olish, keyin paddon qabulini sinash.','Snapshot rad. Direct natija hamda paddon holatini hujjatlash, bir QRdan ikki stock chiqmasligi va ledger bog‘lanishini solishtirish.','wip.waiting.direct wip.waiting.receive stock.absent.accept','ww fg fgdb wwdb','P0')
spec('can_resume','Producer chiqimi paused, boshqa apparatda in_use.','Umumiy lookup, batch QR Resume va QRsiz session Resume ni alohida sinash.','Boolean va WIP holati birga qayd qilinsin. QR rad. QRsiz davom mos shartlarda downstream egasini o‘zgartirmaydi.','output.paused.resume_qr output.paused.resume_run','qrflags outresume resume')
