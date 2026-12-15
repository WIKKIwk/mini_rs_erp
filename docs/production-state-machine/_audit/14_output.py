ref('outrecord','s:service_progress_support_parts/batch_status_for_progress_action',(1,10),(24,112),'apply_rezka_frame_metadata','progress_batch_source_input_links')
ref('outtime','s:service_progress_support_parts/batch_status_for_progress_action',(317,356),(448,495))
ref('outsql','p:progress/helpers_parts/put_order_progress_batch_tx',(1,12),(64,109),145)
ref('corrsql','p:progress/helpers_parts/put_order_progress_batch_tx',(189,214),(230,255),(320,376))
ref('outclock','g:151',(128,158))
ref('outwip','s:progress_status','from_batch','flow_status_for_batch','derive_order_flow_and_stock_status')
ref('outresume','s:service_progress_parts/build_resumed_progress',(250,287),(320,366))
ref('outreprint','h:progress_qr_parts/production_map_progress_qr_reprint','production_map_progress_qr_reprint',(38,49),(135,150))
ref('outcorr','s:service_progress_correction','correct_recorded_rezka_frame',(124,182),(187,222))
ref('outapi','h:progress_qr','production_map_progress_qr_lookup','production_map_progress_qr_report','production_map_progress_qr_history','production_map_progress_batch_correct')
ref('frames','s:rezka_output_report',(21,80),(81,130),(140,179))
ref('frwrite','s:service_progress_parts/build_output_progress',(86,107),(177,209),(240,272),(284,305),(385,417),(452,482))
ref('recsettle','p:reactivation/reclose','settle_input','settle_raw')
ref('reclaim','p:reactivation_parts/preview',(254,308),'release_reservations_tx',(399,432))
ref('wipcheck','g:193',(1,4))
group('t:rezka_wip_completion_waste',"""fclock 239 Freeze saqlaydi, oddiy chiqim va Resume keyingi sikl vaqtini almashtiradi.
froll 291 Yangi soat continuous RollComplete chegarasida.
flegacy 328 Eski run uchun Freeze oldidan clock.
ftime 365 Avval yozilgan kadr vaqti sikl yopilganda yangilanmaydi.
finter 531 Oraliq kesishda so‘nggi WIPgacha chiqindi kutiladi.
ffinal 536 Final chiqindi hisoboti saqlanadi.
fupstream 541 Hali ochiq upstream bo‘lsa chiqindi kechiktiriladi.
fissues 561 Alohida yozilmagan muammolar chiqindisi tarixda.
fnext 593 Keyingi siklda eski chiqindi yo‘qolmaydi, takror ham bo‘lmaydi.""",'memory')
tst('fpg','t:rezka_wip_completion_waste',617,'PGda issue chiqindi tarixi va ledger.','postgres')
group('s:service_progress_correction',"""corrslot 257 Kadr qiymati yangilanadi, ID va chiqindi o‘zgarmaydi.
corrdiff 274 Begona cycle va ziddiyatli slot o‘zgarmaydi.
corrm 291 O‘lchangan metr.
corrref 308 Legacy va explicit etalon farqi.
corrper 324 Peremotka etalon emas.
corrneg 345 Manfiy, cheksiz va fizik nol rad.""")
tst('corrpg','p:progress/correction_tests',10,'PG audit, reference, stale rad etilganda qiymatlar saqlanadi.','postgres')
group('e:src/http/admin_route_tests/queue_progress/rezka_recorded_outputs',"""frweight 7 Rulon vazni va slot replay.
frclose 469 Individual → Complete, batch va print qayta yaratilmaydi.
frcorrect 474 Birinchi kartani tuzatib keyin yopish.
frref 479 Tartibsiz saqlashda birinchi etalonni saqlaydi.
frpart 484 Oraliq guruh va bulk Pause.
frpaused 489 Barchasi oldindan saqlansa Resume ularni qayta ishlatmaydi.
frlabels 494 Ikki nusxa etiketka, bitta identifikator.
frissue 672 Muammoli oxirgi karta, Detach va Resume.
frall 676 Barchasi issue, QRsiz Detach va Resume.
frlast 680 Final aralash holat yopiladi.
frwaste 684 Barchasi issue, QR yo‘q va chiqindi saqlanadi.
frrefissue 689 Issue sog‘lom karta etaloni bo‘lmaydi.""",'http')
group('e:src/http/admin_route_tests/queue_progress/correction_integrity',"""cdiam 225 Diametrni olib tashlash rad.
cgross 230 Gross yo‘qolishi rad.
clength 235 Metrni faqat kgga almashtirish rad.
ctare 240 O‘lchangan bobina saqlanadi.
cclosed 259 Yopilgan siklda ham tara saqlanadi.
czero 275 Oldindan ma’lum nol chiqindi yo‘qolmaydi.
crace 331 Parallel description tahririda bir audit.
clegacy 369 Tarixiy tara yo‘qligi correctionga to‘sqinlik qilmaydi.
cper 392 Peremotka locked va etalon emas.""",'http')
role('correction','Asl ijrochi yoki tanilgan alias','AdminAccess | ProductionMapManage | ApparatusQueueRead | ApparatusQueueManage, route scope ham kerak.','Ref majburiy. Boshqa ref bo‘lsa oxirgi 500 ta mos batchda egalik izlanadi, PG valid_from va valid_to ni created_at ga solishtiradi.','Batchning original kanonik apparati. Servisning o‘zida joriy assignmentga tenglik guardi ko‘rinmadi.','Waiting, layer remainder emas.','outapi outcorr corrsql')
role('reprint','Admin, brigader, aparatchi, rezka master, Werka chegarasi, egasi','AdminAccess | ProductionMapManage | ApparatusQueueRead | ApparatusQueueManage | WerkaAccess va router.','Rezka master apparat bo‘yicha, admin workspace, Werka va aparatchi yoki worker_ref mos. Training alohida.','Rezka master uchun assigned batch.apparatus.','QR yoki ID mavjud.','outreprint')
guard('outcorr','Egasi, waiting, expected_revision > 0 va mos, fizik musbat o‘lchov, sabab va o‘zgargan qiymat. Layer remainder rad. Ma’lum nol total_waste saqlanishi mumkin. Tarixiy rezka include_bobina_in_net rejimi amal qiladi.','outcorr corrsql','Locked, Forbidden, Unchanged, Conflict yoki metrics xatosi.','qfix qfixbad corrneg ctare cclosed czero cper crace')
guard('outqr','QR orqali o‘sha order va apparatda Resume. Session mavjud, status paused yoki roll_detached, action resumable va WIP waiting. Laminatsiya qoldig‘i alohida.','outresume bstat','ProgressBatchNotResumable.','qfinal qdetach')
guard('outprint','Mos batch va ruxsat. Reprint uchun worker_ref, rol yoki rezka master scope.','outreprint','Forbidden yoki topilmadi.')
guard('frcycle','cycle_id, kadr sonlari va saqlangan kartalar mos. Bitta karta, indeks 1…N. Karta yozishda umumiy chiqindi yo‘q. Issue o‘lchovlarsiz, peremotka bilan o‘zaro istisno. Peremotka sababi ≤250 belgi va alohida saqlanishi kerak.','frames frwrite','RezkaOutputCycleConflict, RezkaFrameCountMismatch yoki ProgressInputInvalid.','frweight frclose frissue cper')
ent('output','Ishlab chiqarish natijasi','mini_progress_batches.batch_id, qr_payload, session_id','mini_progress_batches.status, action, revision va ishlab chiqarish vaqti','Producer statusi. WIP status va stock alohida o‘qlar. Bitta session bir nechta natija beradi, issue natijasida QR bo‘lmasligi ham mumkin.','outrecord bstat outwip outsql','Pause, Detach yoki Complete/RollComplete yangi ID beradi. Eski IDda faqat maxsus QR Resume statusni resumed qiladi. Yangi ish eski fizik natijani o‘chirmaydi.','session queue wip roll frame journal mold')
sts('output',"""absent Joriy natija uchun ID yozilmagan.|outrecord|absence
paused action=pause va status=paused. Keyingi stage foydalanishi mumkin.|outrecord outwip
roll_detached action=detach_roll va status=roll_detached. Printer uchun last_detached_output_batch_id ham bor.|outrecord frwrite
completed action=complete yoki roll_complete, status=completed. Ish sessiyasi RollComplete dan keyin active qoladi.|outrecord ostatus
resumed QR Resume shu batchni belgilagan. work_status=in_progress, WIP boshqa ustunda.|outresume outwip""")
facet('output','time','paused roll_detached completed resumed','production_started_at ≤ production_completed_at. Eski started NULL bo‘lishi mumkin.','Trigger vaqtni qayta yozdirmaydi. Bir sikldagi kadrlar birga boshlanib, mustaqil tugaydi.','outclock outtime outrecord','ftime fclock rptime')
facet('output','parent','paused roll_detached completed resumed','parent_batch_id, payload.source_input_links, stage_node_id, next_stage_node_id','Bir nechta Merge manbasi bo‘lsa faqat parent yetarli emas.','outrecord batch','qchild')
facet('output','corrected','paused roll_detached completed resumed','revision > 1 va old/new qiymatli corrections','Takror tahrirda yangi revision kerak.','corrsql outcorr','qfix corrpg')
facet('output','coated','paused roll_detached completed resumed','flexo_lak_coated yoki flexo_lak_return_route mavjud','Lak orqali o‘tganlik va qaytish marshruti.','outrecord')
for a,t,label,g in [('pause','paused','Domen Pause','queue_output'),('detach','roll_detached','DetachRoll yoki worker Pause','queue_output'),('record','completed','Rezka RollComplete karta yoki to‘liq sikl','frame'),('finish','completed','Complete','queue_output')]:
    action('output',a,'absent>'+t,label,'queue','Mos run va yangi jismoniy chiqim. Bir kadr issue yoki oldin saqlangan bo‘lsa unga yangi batch yo‘q.',g+' queue_cas','outrecord outsql frwrite outtime qtx qnormalize','Yangi output, revision=1 va physical start/end.','session wip roll journal frame',add='mini_progress_batches, progress event',upd='session payload, queue',hist='QR, actor, vaqt, manba, o‘lchov va qolip',journal='Production fakt va tarix o‘qilishi.',side='Yorliq so‘rovi ham bo‘lishi mumkin.',back='Correction chegaralangan. Reopen asl natijani o‘chirmaydi.',flow='queue',other='-')
action('output','resume_qr','paused,roll_detached>resumed completed,resumed,absent>D','Producer QR bilan davom','queue','O‘z outputi, oldingi bosqich inputini almashtirish emas.','outqr queue_first','outresume outwip outsql','status=resumed va payload. WIP waiting saqlanadi.','session wip queue',upd='batch, session actor/status',hist='Resume event va oldingi batch QR',back='Batch yangilanishida Re-pause checkpoint cheklovi.',flow='queue',deny='Status resumable emas yoki QR mavjud emas.')
action('output','resume_run','paused,roll_detached>=','QRsiz oddiy Resume','queue','Davom uchun sessionning mos chiqimi.','resume','resume outresume qtx','Oldingi batch qiymatlarini saqlaydi.','session queue wip',hist='Session yangilanadi, yangi Resume hodisasi.',back='Checkpoint bo‘lsa Re-pause.',flow='queue',other='-')
action('output','correct','paused,roll_detached,completed,resumed>= absent>D','O‘lchov yoki izohni tuzatish','correction','Correction guardlariga mos yozuv.','outcorr','outcorr corrsql outapi outclock','Revision +1. Joriy rezka kartasiga va qolip hisobiga ham tegishi mumkin.','session frame journal mold wip',add='mini_progress_batch_corrections',upd='batch, mos ochiq run JSON, qolip metri',hist='old_values, new_values, actor va reason',journal='QR read joriy qiymat va tuzatishlarni ko‘radi.',side='notify_live',back='Yangi revision bilan yangi correction. Eski audit o‘chmaydi.',flow='correction',deny='BatchNotFound.')
action('output','reprint','paused,roll_detached,completed,resumed>= absent>D','Etiketkani qayta chiqarish','reprint','Asl QR saqlangan.','outprint','outreprint','Batch holatiga tegmaydi.','roll',side='Printerga ayni QR, peremotka nomi saqlanadi.',flow='reprint',deny='Batch topilmadi.',replay='Yana nusxa chiqishi mumkin.')
cover('output.absent.pause',vsx='qfinal qflow qsource qrez')
cover('output.absent.detach',vsx='qdetach qmulti')
cover('output.absent.record',vxh='ftime froll tmprezka',da='frlabels')
cover('output.absent.finish',vsx='qflow qchild')
cover('output.paused.resume_qr',vsx='qfinal')
cover('output.roll_detached.resume_qr',vsx='qdetach')
cover('output.roll_detached.resume_run',vsxh='qused qdone')
cover('output.completed.correct',vh='qfix',ngd='qfix qfixbad',a='frcorrect crace')
pair('qfinal','output.absent.pause output.paused.resume_qr')
pair('qdetach','output.absent.detach output.roll_detached.resume_qr')
pair('qused qdone','output.absent.detach output.roll_detached.resume_run')
inv('output_clock','Bitta ishlab chiqarilgan batch vaqti qayta hisoblanmaydi. Yangi fizik sikl oddiy chiqimdan keyingi Resume yoki to‘liq RollComplete bilan boshlanadi.','output session frame','output.*.record output.*.pause output.*.detach output.*.finish output.*.correct session.*.resume session.*.resume_temp','Physical timestamp, PG trigger, vaqtinchalik pause va merge soatni ushlab turadi.','Eski yozuvlarda production_started_at noma’lum bo‘lishi mumkin.','outtime outclock outrecord','ftime fclock froll flegacy tmpclock rptime','Ikki alohida kadr, correction, vaqtinchalik pause va transferdan keyin tarix vaqtlarini solishtirish.')
inv('output_edit','Revision va egalik birga tekshiriladi, eski qiymat auditda turadi.','output frame mold session','output.*.correct','Servis tekshiruvi va PG UPDATE WHERE, corrections yozuvi bir tx.','Alias 500 qatorli old tekshiruvda topilmasa SQLgacha bormaydi.','outcorr corrsql','qfix qfixbad corrpg crace','Tarixiy alias, 501-batch va bir vaqtdagi downstream claim.')
link('output','session','Recorded kadr tuzatildi','Aynan o‘sha cycle, batch, slot va ochiq status mos bo‘lsa payload yangilanadi.','corrsql outcorr','corrpg corrslot corrdiff')
link('output','wip','QR bilan producer Resume','Batch status resumed bo‘lgani uning wip_status ini consumed qilmaydi.','outresume outwip','qfinal qdetach')
ref('frintent','q:execution',(51,58),(179,189),(308,315))
ref('frrev','q:execution_parts/queue_action_intent',(303,311))
ref('frref','s:service_progress_correction',(6,39))
ent('frame','Rezka kadr kartasi','session_id + rezka_output_cycle + frame_index (1 dan)','mini_order_run_sessions.payload_json.rezka_output_report, yakunda progress event','Sikl ichidagi bitta uyacha. Karta individual saqlansa yakunda mavjud slot qayta ishlatiladi.','frames frwrite frintent frref','Saqlanmagan → o‘lchangan, issue yoki peremotka. Yopilgan sikl reporti tozalanadi. Keyingi sikl IDsi yangi.','session roll output wip waste')
sts('frame',"""pending Joriy cycle da slot saved ichida yo‘q.|frames|derived
measured batch_id va QR bor, issue_note va peremotka_reason yo‘q.|frames frwrite|payload
issue Muammo izohi bor, miqdor va batch yo‘q.|frames frwrite|payload
peremotka Sabab bor va QR batch yaratilgan, etalon bo‘lmaydi.|frames frwrite frref|payload
closed Oldingi cycle tugagan, yangi cycle ID va tozalangan joriy report, oldingi event saqlanadi.|frwrite|history|IMPLEMENTED|cycle""")
facet('frame','reference','measured','rezka_reference_frame_index va sog‘lom saved slot mos','Explicit etalon yoki fallback. Issue va peremotka o‘tkaziladi.','frref frames','corrref corrper frref frrefissue')
facet('frame','retry','measured issue peremotka','Saved slot va yangidan berilgan input teng','Yangi fizik batch yaratilmaydi. Butun HTTP javob va event soniga tenglik kafolati degani emas.','frames frwrite','frweight')
for a,state_,msg in [('measure','measured','Fizik rulon o‘lchovi'),('issue','issue','Ishlab bo‘lmagan karta'),('rewind','peremotka','Qayta o‘rash belgisi')]:
    action('frame',a,'pending>'+state_,msg,'queue','Rezka va RollComplete, rezka_record_frame_index bor.','frame frcycle','frintent frames frwrite frrev qtx','Recorded slot kiritiladi. Joriy cycle qoladi.','session output wip roll',add='progress event'+(' va QR batch' if a!='issue' else ', batch yo‘q'),upd='rezka_output_report va revision',hist='Oldingi slotlar saqlanadi.',side='Yangi etalon faqat sog‘lom karta uchun.',flow='queue',other='-',replay='Alohida repeat va replace.')
action('frame','repeat','measured,issue,peremotka>= closed>D','O‘sha slotni aynan takrorlash','queue','Aynan kirim va cycle mos.','frcycle','frames frwrite frrev','Yangi batch va saved slot yo‘q.','output session',upd='Queue amali o‘tsa run va revision',hist='Amal eventini fizik natija bilan tenglashtirmaslik kerak.',flow='queue',other='-',deny='Eski cycle qabul qilinmaydi.')
action('frame','replace','measured,issue,peremotka,closed>D','Save paytida boshqa input bilan slotni bosish','queue','Takror save.','frcycle','frames','O‘zgarish yo‘q.','session output',flow='queue',other='-',deny='Boshqa input yoki cycle conflict. Correction alohida amal.')
action('frame','correct','measured>= issue,peremotka>D','Karta batchini correction bilan yangilash','correction','Joriy record, batch, cycle va saqlangan fizik o‘lchovlar mos.','outcorr','outcorr corrsql frref','Reference va saved slot miqdori yangilanadi.','output session',add='Correction audit',upd='rezka_output_report',hist='Slot, QR, boshqa kadrlar saqlanadi.',flow='correction',other='-',deny='Issue batchsiz, peremotka waiting emas.')
action('frame','close','pending,measured,issue,peremotka>closed closed>D','Guruh hisoboti orqali siklni yopish','queue','Individual record emas. Hisobot kadrlar soni va oldingi slotlarga mos.','frcycle queue_output','frames frwrite outtime','Saved slotlar saqlangan qiymatdan olinadi, hisob va chiqindi yakunlanadi.','session roll output wip waste',add='Yopish eventi va qolgan sog‘lom outputlar',upd='cycle ID, report bo‘sh, barcha individual saqlanganda ham marker',hist='saved output IDs, issue va waste',side='Oddiy Pause yoki Detachda saved bo‘lsa QRsiz Resume uchun marker.',flow='queue',deny='Eski cycle ID berilsa rad.')
cover('frame.pending.measure',vxs='ftime tmprezka',va='frweight frclose frlabels',h='ftime')
cover('frame.pending.issue',vsa='frissue frall frlast frwaste')
cover('frame.pending.rewind',vag='cper')
cover('frame.measured.correct',vax='frcorrect',g='corrslot corrdiff',ng='cdiam cgross clength')
cover('frame.peremotka.correct',nag='cper')
cover('frame.pending.close',vx='ffinal fissues',a='frpart frlast')
cover('frame.measured.close',vsxh='ftime',a='frclose frpaused frcorrect')
cover('frame.issue.close',vasx='frissue frall frlast frwaste')
cover('frame.peremotka.close',vas='cper')
pair('ftime frclose','frame.pending.measure frame.measured.close')
pair('frcorrect','frame.pending.measure frame.measured.correct frame.measured.close')
pair('frall frissue','frame.pending.issue frame.issue.close')
pair('cper','frame.pending.rewind frame.peremotka.correct')
scenario('frames','Bitta kadr → correction → umumiy Finish','frame.pending.measure frame.measured.correct frame.measured.close','Egasi waiting kadrni mos revision bilan tuzatadi. Yakunlangan kartaga mos hisobot beriladi.','Bitta QR va tuzatish auditi.','Yangi sikl yoki Finish.','frames frwrite corrsql','frcorrect',boundary=True)
inv('frame','Har bir individual slot uchun ayni cycle da ko‘pi bilan bitta fizik batch. Issue QR yaratmaydi.','frame output session','frame.*.measure frame.*.issue frame.*.rewind frame.*.repeat frame.*.close frame.*.correct','Deterministik ID, recorded input tengligi, duplicate skip va revision.','Yakuniy bulk save va bir vaqtdagi correction yoki o‘zgargan layout.','frames frintent frwrite corrsql','frclose frpart frcorrect frall frlabels','Ikki parallel card retry va stale close. Print side effectni ham sanash.')
link('frame','wip','Peremotka qayd etildi','QR yaratiladi. Oddiy WIP statistikasiga va sog‘lom referencega kirmaydi.','frwrite frref wipcheck outwip','cper')
spec('frretry','Bir siklda 3 slot. 1 karta yozilgan, 2 issue, 3 saqlanmagan.','1 ni ikki marta ayni qiymat bilan saqlash, keyin boshqacha qiymat va stale close.','1 uchun bir fizik batch, 2 uchun QR yo‘q. Farqli input va stale cycle rad. Printlar soni alohida qayd qilinsin.','frame.measured.repeat frame.measured.replace frame.measured.close','frames frwrite frrev')
