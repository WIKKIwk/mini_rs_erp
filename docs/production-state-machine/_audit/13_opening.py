many('c:service_opening_wip',opcreate=[(10,52),(54,124),(128,195)],opdelete='delete_opening_wip_batch',optarget='opening_wip_target_stage',oppass=['normalize_opening_wip_input','validate_opening_wip_batches'])
ref('ophttp','h:opening_wip',(59,89),(124,147),'production_map_opening_wip_print',(237,277),(325,349),'production_map_opening_wip_qr_report')
ref('opstat','c:opening_wip','OpeningWipIntakeStatus','OpeningWipQuantityBasis','OpeningWipBatchStatus')
ref('opdb','p:opening_wip_helpers','create_opening_wip',(258,274),'insert_opening_wip_batch_tx')
ref('opvoid','p:opening_wip_helpers','delete_opening_wip_batch',(333,375),(377,420))
ref('opclaim','p:opening_wip_helpers_parts/update_opening_wip_batch_tx','update_opening_wip_batch_tx','validate_opening_remainder_resume_tx')
ref('oplink','s:service_progress_support_parts/progress_batch_payload','opening_wip_batch_in_use','opening_wip_batch_processed','opening_wip_batch_waiting')
ref('opqr','s:service_progress_parts/progress_batch_for_qr',(100,162))
ref('opddl','g:79',(1,4),(25,30),(54,69))
ref('opmetric','g:80',(1,15))
ref('opsoft','g:84',(1,25))
ref('opres','g:186',(1,28))
group('c:tests/opening_wip',"""opstrict 126 Opening bilan ham strict priority ishlaydi.
opunique 210 Har batch alohida, replay bir marta.
opweight 262 Passport va operationga xos diametr.
oplocation 297 Location haqiqiy uskunaga teng bo‘lishi kerak.
opstarted 404 Noto‘g‘ri kirish va kech qolgan oddiy intake rad.
opconflict 439 Bir key va turli so‘rov rad.
opnext 464 Source faqat keyingi stage. Start → Complete, qolgan batch queuega ta’sir qiladi.
opalt 620 Har bir qonuniy muqobil stage tanlanadi.
opagain 698 Oldingi target completed bo‘lsa ham yangi partiya bilan kirish.
opvoid 829 Birinchi va oxirgi batch void. Ikkinchisida cancelled.
opused 868 Rol va ishlatilganlik cheklovi.
opmixed 941 Aralash manbalarning tanlanmagani sarflanmaydi.
opmerge 1058 Merge uchun boshqa waiting kerak.
oppriority 1110 Yashirin completed order ham priorityga kiradi.""",'memory')
role('opdelete','Admin yoki brigader','AdminAccess | ProductionMapManage va admin workspace, servisda yana admin | brigader','Yaratgan odamga tenglik sharti yo‘q','Batchga qarab','Confirmed va izsiz waiting','ophttp opdelete opvoid')
guard('opnew','Key va order bo‘sh emas, 1…500 rulon. Qiymat berilsa chekli va musbat. Metr, kg, bobina majburiy. Diametr aynan Cut uchun. Unknown rad. Yangi yozuvga terminal order yaramaydi.','oppass opcreate opmetric','OpeningWipInvalidInput yoki OrderAlreadyCompleted.','opweight')
guard('opentry','Manba juftligi yo‘q. Entry birinchi, current_location xaritadagi apparat. Navbatdagi istalgan aniq non-pending yozuv rad.','opcreate','EntryMismatch, LocationMismatch, OrderAlreadyStarted.','oplocation opstarted')
guard('opsource','Source apparatus + node birga, ikkalasi mos va keyingi ish mavjud. Avval ishlagan orderga ham mumkin.','opcreate optarget','SourceMismatch yoki SourceFinalStage.','opnext opalt opagain')
guard('opkey','Key yangi yoki request_fingerprint mos. Target va qiymat normalizatsiyasidan keyin replay lifecycle tekshiruvidan oldin.','opcreate opdb opddl','OpeningWipIdempotencyConflict.','opunique opconflict')
guard('optarget','Confirmed, waiting, mos order va bosqich. Source uchun bevosita keyingi tanlangan tarmoq, legacy uchun resume_apparatus va node.','opqr optarget opclaim','ProgressBatchNotAccepted yoki mos QR so‘raladi.','opnext opalt opmixed')
guard('opvoid','Role va workspace, confirmed, waiting, used_by va processed_by bo‘sh. PG session, progress event va child progress batch lineage yo‘q. Void replay bundan oldin.','opdelete ophttp opvoid opsoft','OpeningWipDeleteForbidden yoki OpeningWipDeleteLocked.','opused opvoid')
ent('intake','Boshlang‘ich WIP kirim hujjati','intake_id va global idempotency_key','mini_opening_wip_intakes.status','Bir kirimga ko‘p mustaqil QR. Eski ishlab chiqarish tarixini to‘ldiruvchi fakt.','opddl opstat opcreate opdb','Bir so‘rov birdan confirmed. Barcha batch void bo‘lsagina cancelled. Processed batchni void qilib bo‘lmaydi.','opening order map')
sts('intake',"""absent Shu key bo‘yicha kirim yo‘q.|opdb|absence
confirmed status=confirmed, bitta yoki ko‘p batch. Barchasi processed bo‘lsa ham confirmed.|opstat opvoid
cancelled status=cancelled, oxirgi batch void qilingan.|opvoid opstat|stored|IMPLEMENTED|row""")
for a,g,t in [('entry','opentry','Entry va location orqali'),('source','opsource','Manba stage orqali')]:
    action('intake',a,'absent>confirmed',t,'mgr','Yangi key, order xaritasi mavjud.','opnew opkey '+g,'opcreate oppass opdb ophttp','Intake va barcha batch bitta tranzaksiyada.','opening order map',add='intake, N batch',hist='actor, fingerprint, intake note, vaqt',side='QR va lookup imkoniyati.',back='Har bir yaroqli batchni void qilish.',flow='opening',other='-',replay='Alohida replay satri.')
action('intake','replay','confirmed,cancelled>=','Keyni qayta yuborish','mgr','Mos normalizatsiyadan so‘ng bir xil fingerprint.','opkey','opcreate opdb','Mavjud hujjat qaytadi, holat qayta ochilmaydi.','opening',flow='opening',other='-')
action('intake','void','confirmed>confirmed:another confirmed>cancelled:last cancelled>cancelled:retry','Bitta batch DELETE','opdelete','another — boshqa non-void bor, last — yo‘q, retry — void batch.','opvoid','opvoid opsoft ophttp','Faqat last intake.statusni o‘zgartiradi. Retry mavjud yozuvni qaytaradi.','opening',upd='Batch, oxirgisida intake. Retryda yo‘q.',hist='Void ma’lumoti turadi.',flow='opening_delete',other='-',reverse=True)
ent('opening','Boshlang‘ich yarim tayyor rulon','batch_id, intake_id + sequence_no, unikal qr_payload','mini_opening_wip_batches.wip_status','Progress WIP bilan birlashadigan, mustaqil shtrix va kirim manbali batch.','opstat opddl opclaim opsoft','Intake yoki qatlam qoldig‘i → waiting → in_use → processed. Izsiz waiting → void. Bekor qilish va qaytarish cheklangan.','intake wip session scan queue')
sts('opening',"""absent Shu batch yaratilmagan.|opdb|absence
waiting wip_status=waiting, tanlash uchun confirmed va stage mosligi ham kerak.|opqr opclaim
in_use wip_status=in_use, used_by_session_id va apparatus belgilangan.|opclaim oplink
processed wip_status=processed, processed_by mavjud. Merge va qatlam qaytarishi ham shu qiymatdan foydalanadi.|opclaim oplink merge opres
void wip_status=void va voided_at bor. QR saqlanadi.|opsoft opvoid|stored|IMPLEMENTED|row""")
facet('opening','estimate','waiting in_use processed','quantity_basis=estimated yoki measured. quantity va uom to‘ldirilgan.','Passport. Unknown qiymatiga eski SQL ruxsat beradi, yangi create rad etadi.','opddl opmetric oppass','opweight')
facet('opening','residual','waiting in_use processed void','parent_batch_id IS NOT NULL','Intake pasporti va yangi QR, eski parentni trigger himoya qiladi.','opres opclaim')
action('opening','create','absent>waiting','Intake tasdiqlanishi','mgr','Intake entry yoki source.','opnew opkey','opcreate opdb opddl','Yangi waiting batch.','intake queue',add='mini_opening_wip_batches',side='QR va yorliq qiymatlari.',back='Void cheklangan.',flow='opening',other='-')
action('opening','lookup','waiting>= absent,in_use,processed,void>D','Lookup QR yoki moslar ro‘yxati','queue','Order, target va QR yoki batch ID.','optarget','ophttp opqr optarget','O‘qish, claim qilmaydi.','queue',flow='opening_lookup',deny='Aniq QR uchun confirmed waiting bo‘lmasa qabul qilinmaydi.',owner='Admin workspace yoki map manager, boshqalarga assignment kerak.')
action('opening','label','waiting,in_use,processed>= absent,void>D','Yorliqni chiqarish','mgr','Confirmed intake va void bo‘lmagan QR.','','ophttp opstat','Status almashmaydi.','intake',side='Printer driverga progress label.',flow='opening_label',deny='Lookup topilmadi yoki void.')
for a,g,refx,trigger in [('start','queue_first queue_input','start','Start tanlovi'),('merge_in','merge','merge','Merge yangi kirimi'),('resume','resume','resume rswork','Bo‘shagan joyga qayta kirim')]:
    action('opening',a,'waiting>in_use absent,in_use,processed,void>D',trigger,'queue','Yangi tanlov. Oldingi band input bilan oddiy Resume boshqa yo‘l.','optarget queue_scope '+g,refx+' opqr opclaim oplink qtx','waiting → in_use CAS.','session queue scan',upd='used_by_session_id, used_by_apparatus, updated_at',hist='input_wip_source_kind=opening_wip va batch ID',side='Boshqa ishga ko‘rinmaydi.',back='Mos checkpoint yoki ishlatilmagan scan.',flow='queue',deny='Yangi claim uchun waiting talab qilinadi.',material='Opening WIP QR.')
action('opening','hold','in_use>=','Pause, Detach, RollComplete yoki vaqtinchalik tanaffus','queue','Mos band kirim.','queue_scope','output tp oplink','Kirim o‘sha egasida qoladi.','output session',flow='queue temporary',other='-')
action('opening','process','in_use>processed','Complete yoki Merge eski kirimi','queue','Band input ayni run egasida.','queue_scope queue_cas','output merge opclaim oplink','in_use → processed.','session output scan queue',upd='processed_by va vaqt',hist='Kirim ID, output lineage',back='Oddiy ishlatilgan kirim qaytmaydi. Sarfsiz merge scan alohida.',flow='queue',other='-')
action('opening','cancel','in_use>waiting','Cancel Start','worker','Opening kirim untouched.','cs_undo','csc csex','Oldingi snapshotdan batchni tiklaydi.','session scan',upd='wip_status, used/processed, vaqt',hist='Audit izi, intake ID va QR turadi.',flow='cs',reverse=True,other='-',owner='Aparatchi va token egasi.')
action('opening','unscan','in_use,processed>waiting','Ishlatilmagan scan qaytariladi','worker','Processed faqat sarf bo‘lmagan splice dalili bilan.','scan_undo','scan scdb scop csc','Saqlangan oldingi yozuv qaytadi.','session scan',upd='Opening holati, receipt returned_at',hist='Receipt va yangi progress event.',flow='return_scan',reverse=True,other='-')
action('opening','remove','in_use>waiting','Laminatsiya handoffdan yechish','queue','Paused kirim qo‘lda topshirilgan.','handoff','handoff oplink opclaim','Kirim egasi bo‘shatiladi.','session',upd='used_by va processed_by tozalanadi.',flow='queue',reverse=True,other='-')
action('opening','void','waiting>void void>void absent,in_use,processed>D','DELETE batch','opdelete','Batch topilgan. Avval void bo‘lsa o‘sha yozuv qaytadi.','opvoid','opvoid opdelete opsoft ophttp','Jismoniy o‘chirish yo‘q.','intake queue',upd='voided_at va actor, ehtimol cancelled intake. Replayda yo‘q.',hist='QR saqlanadi.',flow='opening_delete',reverse=True,deny='Topilmagan, band yoki ishlatilgan batchni void qilib bo‘lmaydi.')
cover('intake.absent.entry',v='opunique',ng='opstarted oplocation opweight')
cover('intake.absent.source',vx='opnext opagain opalt')
cover('intake.confirmed.replay',vd='opunique',ng='opconflict')
cover('opening.absent.create',vx='opunique opnext')
cover('opening.waiting.start',vsx='opnext opagain opmixed',ng='opnext opstrict')
cover('opening.in_use.process',vsx='opnext opagain')
cover('opening.in_use.cancel',vrh='csopening')
cover('opening.in_use.unscan',vrh='scanopening')
cover('opening.waiting.void intake.confirmed.void.another intake.confirmed.void.last',vrxs='opvoid')
cover('opening.waiting.void',ng='opused')
pair('opnext','opening.absent.create opening.waiting.start opening.in_use.process')
pair('opvoid','intake.absent.entry intake.confirmed.void.another intake.confirmed.void.last')
pair('opunique','intake.absent.entry intake.confirmed.replay')
link('opening','queue','Yangi mos kirim','Yopilgan targetga yana Start taklif qilinishi mumkin. Strict navbat saqlanadi.','opcreate optarget qseq','opagain oppriority opstrict')
inv('opening','Qabul qilinadigan opening batch confirmed hujjatning mos targetli waiting QRi.','opening intake session','opening.*.start opening.*.merge_in opening.*.resume opening.*.void','Source → next stage yoki legacy location, CAS bilan waiting.','Legacy unknown DBda qolishi mumkin. SQL cheklovining o‘zi route tekshirmaydi.','opddl optarget opclaim opqr opvoid','opnext opused opalt','Muqobil stansiyadan bir QRga parallel Start.')
rev('void','Confirmed intake N ta QR beradi.','Waiting ni void, oxirgisida intake cancelled.','QR, passport, ID, void vaqti va actor.','Bandlik va lineage rad etadi.','Void replay statusni saqlaydi. Shu key intake ni tiriltirmaydi.','opvoid opcreate opsoft','opvoid opused')
scenario('opening','Intake → Start → Finish → yangi source intake → Start','intake.absent.source opening.waiting.start opening.in_use.process intake.absent.source opening.waiting.start','Mos next stage va hali terminal bo‘lmagan orderda qayta kirish ishlaydi.','Birinchi processed, boshqa QR waiting.','Yangi run boshqa batch uchun.','opcreate optarget opclaim','opagain',loop=True,boundary=True)
anomaly('opening','UNREACHABLE_IN_CREATE','quantity_basis=unknown.','SQL va enum taniydi. normalize dan keyingi create validatsiyasi rad etadi. Eski DB yozuvi mavjudligi UNKNOWN.','Yangi batchda haqiqiy yoki taxminiy miqdor va pasport.','opddl oppass opstat','opweight')
spec('opqr','Confirmed va waiting opening, ikkita ruxsatli muqobil target.','Bir vaqtda har ikki target Start beradi.','Faqat bitta claim, bitta session. Yutqazgan targetda queue yoki receipt o‘zgarishi yo‘q.','opening.waiting.start','opclaim qtx optarget')
