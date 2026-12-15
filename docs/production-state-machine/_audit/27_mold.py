ref('molw','a:qolip/support','ensure_qolip_access','ensure_qolip_owner_access','accessible_qolip_block','qolip_code_is_accessible')
ref('molhttp','a:qolip_parts/part_02','checkouts','checkout_return_preview','checkout_return','location_move','location_move_batch')
ref('molapi','a:qolip_parts/part_01','blocks','product_specs','product_specs_batch','locations')
ref('molcat','l:qolip/service_impl_parts/part_01','upsert_product_specs','delete_product_specs','prepare_qolip_for_order_start',388,408,422,'prepare_qolip_code_for_order_reacquisition')
ref('molsvc','l:qolip/service_impl_parts/part_02','upsert_location','issue_checkout_from_location','return_checkout','move_locations')
ref('molloc','b:postgres_qolip/locations','save_location','move_location_to_cell_in_transaction',297,317,332)
ref('molout','b:postgres_qolip/checkouts','save_checkout_tx',67,133,142,158)
ref('molret','b:postgres_qolip/checkouts_parts/restore_checkout_location_tx','restore_checkout_location_tx','return_checkout_to_location','return_checkout_once',101,145)
ref('molstop','b:postgres_qolip/checkouts','return_stopped_session_checkouts_tx',425,452)
ref('molhold','p:qolip/returns','qolip_return_holds','candidates','prepare_qolip_return_tx','blocks_return','queue_head','release_returned_qolips_tx','validate_returned_qolip_resume_tx')
ref('molrel','s:progress','qolip_reacquisition_required','release_returned_qolips','release_frozen_qolips')
ref('molreuse','c:qolip/resume','reusable_qolips_for_resume','reusable_specs')
ref('molpersist','p:progress/helpers',90,108,121)
ref('molcheck','p:qolip/session_helpers','validate_reacquired_qolip_checkouts_tx','reject_qolip_in_use_tx','validate_qolip_set_tx','validate_automatic_qolip_set_tx','validate_common_set_tx')
ref('molcommit','b:postgres_production_map_parts/apply_queue_progress_tx',344,360)
ref('molpolicy','c:qolip_start','is_valid','require_policy','automatic_qolip_set_fingerprint','update_qolip_start_settings')
ref('molppg','p:qolip_start_settings','load','update','require_automatic_tx')
ref('molpsql','g:168',1,3)
ref('molauto','h:qolip_start','production_map_qolip_start_settings','automatic_readiness','resolve_automatic_codes')
ref('molval','h:qolip_validation','production_map_qolip_validate',125,179,190)
ref('molmanual','h:queue_action_completion_support','prepare_qolips_for_bosma_start',151,170,'reject_qolip_in_use')
ref('molflow','h:queue_action_execution','execute_queue_action',64,90)
ref('molscan','h:queue_actions','requires_qolip_scan')
ref('moltrigger','g:174',50,104,118,138)
ref('molcan','p:cancel_start/checkpoint',144)
httptests('qolip_checkout',"""molout 8 Berish locationni kamaytiradi, ortiqcha rad.
molreq 114 Bosma uchun scan shart.
molmatch 185 Mos kod bilan pechat boshlash.
molsolo 508 Faqat katalogdan Start, boshqa orderga blok.
moltx 715 Commit muvaffaqiyatsiz bo‘lsa checkout yo‘q.
molblock 834 Snapshot bo‘yicha block scope.""")
httptests('qolip_return_move',"""molret 4 Return va move, quantity tiklanadi.
molmove 125 Faqat joyi almashadi.
molcell 216 Tanlangan joyga qaytarish.
molbatch 308 Batch move atomar.""")
httptests('qolip_automatic_start',"""molpolicy 208 Admin settings roundtrip.
molauto 271 Readiness mutatsiyasiz, Start fizik to‘plam bilan.
molle 312 Legacy scan va automatic readiness.
molalt 375 Alternativ tanlash va extension.
molre 404 Rework barcha alternativni bloklaydi.
molmiss 470 Yetishmagan qolip ready emas.
molstale 492 Revision va fingerprint eskirgan, aralash input rad.
molbusy 541 Boshqa order faol.
moloff 562 Off holatida manual scan.
molcommon 594 Common set va extensions.
molother 706 Boshqa xodimga berilgan kodni tekshiradi.
molaction 791 Noto‘g‘ri action yoki confirmation rad.
molmat 827 Material gate va readiness mustaqil.""")
httptests('queue_progress/qolip_resume_replacement','molreplace 26 Freeze → Resume replacement, avvalgi outputda tarix qoladi.')
httptests('queue_progress/qolip_chain','moldown 4 Pechatdan rezkaga lineage.')
pgtests('qolip_checkout',"""molstop 80 Faqat shu xodim checkout, bir marta.
molfail 190 Frozen return xatosida rollback.
molleg 228 Eski locklar reconciliation.
moldownpg 254 Downstream lineage printer checkoutni qaytarmaydi.""")
pgtests('qolip_checkout/returns',"""molhold 89 Bosma faol yoki navbat boshi.
molagain 399 Stock xatosi rollback, ikkinchi qaytarish rad.
molrace 436 Lockdan keyingi Resume va reorder.
molrelease 497 Boshqa qarz qoladi.
molbefore 526 Eski tayyorlangan Resume rad.
molowned 589 Boshqa faol ownerni ozod qilib bo‘lmaydi.""")
tst('molcheck','p:qolip/session_helpers',24,'Catalog-only mumkin, fizik checkout egasi tekshiriladi.','postgres')
tst('molbind','p:qolip/automatic_start_tests',10,'Fingerprint va umumiy set commitda tekshiriladi.','postgres')
tst('moltoggle','p:qolip_start_settings',74,'Admitted start policy almashishini kutdiradi.','postgres')
tst('molclear','c:tests/qolip_returns','physical_qolip_return_requires_full_reacquisition_before_resuming','Fizik qaytarishdan keyin Resume to‘liq qolip bilan.')
group('c:qolip/resume',"""molreuse 106 O‘z alternativini qayta ishlatish.
molchanged 119 Tarkib yoki metadata o‘zgarsa yangidan tasdiq.""")
group('l:qolip/service_tests',"""molitem named_combo_uses_only_its_revision_tooling_not_component_molds Nomlangan combo o‘z revisionini oladi.
molmulti multi_product_requires_a_complete_shared_mold_set Barcha mahsulotga to‘liq umumiy to‘plam.
molslash order_start_accepts_slash_code_without_inventing_checkout Katalog kodi checkout yaratmaydi.
molself order_start_accepts_existing_checkout_for_same_worker Oldingi checkout shu odamga.
molwrong order_start_rejects_another_products_qolip_from_same_group Shu guruhdagi boshqa mahsulot rad.""")
group('l:qolip/memory_store_inline_tests',"""molid issue_checkout_rejects_location_identity_mismatch Noto‘g‘ri issue identity rad.
molmismatch return_checkout_rejects_location_identity_mismatch Qaytgandagi identity rad.
molloc put_location_moves_existing_qolip_code_to_new_cell Saqlashda mavjud kod joyini o‘zgartirish.
molatomic batch_move_does_not_commit_partial_updates Noto‘g‘ri batchda qisman saqlanmaydi.
moldelete delete_product_specs_is_atomic_and_rejects_open_checkout Open checkout bilan katalogni o‘chirish rad.
molrename renaming_product_spec_updates_a_warehouse_location Rename joyni ham yangilaydi.""")
role('mold','Qolipchi yoki admin workspace','QolipManage yoki admin workspace','Accessible block va mahsulot ombori. Issue uchun mavjud worker.','Jismoniy return bosma order va queue holatini ham tekshiradi.','Kod, o‘lcham, stock va joy.','molw molhttp molapi')
role('molconfig','Admin workspace manager','AdminAccess, service admin yoki brigader','actor.ref bo‘sh emas.','Global singleton.','Qolip talab qiladigan stansiya.','molauto molpolicy')
guard('molstock','Block, item, warehouse, o‘lcham va location identity mos. Quantity musbat va qoldiqdan ortiq emas. In-use yoki saqlash cheklovi yo‘q.','molout molsvc molw moltrigger','InsufficientStock yoki identity/in-use xatosi.','molout molid molblock')
guard('molmove','Manba va maqsad ochiq, kod mos, ID takrorlanmaydi, row/column valid, batch bitta TX.','molhttp molsvc molloc moltrigger','Target farq qilsa butun harakat rad.','molmove molatomic molbatch')
guard('molset','Scan talabi apparat konfiguratsiyasidan. Mos mahsulot, bir asosiy set va barcha extensionlar. Rework, archive, transfer, paddon yoki boshqa lock yo‘q. Multi-product umumiy set.','molscan molcat molmanual molcheck molflow moltrigger','Mixed/incomplete yoki band.','molmulti molwrong molitem molreq molalt molcommon molre molbusy')
guard('molowner','Open checkout bo‘lsa shu worker va location yo‘q. Stock bo‘lsa checkout tayyorlanadi. Ikkalasi ham bo‘lmasa catalog-only mumkin. Commitda kodlar yana tekshiriladi.','molcat molout molcommit molcheck','CheckoutAssignedToAnotherWorker yoki QolipCodeMismatch.','molself molslash molother molcheck')
guard('molreget','Fizik qaytarilgan print job uchun PG yana tekshiradi. Reacquired flag, lock owner va release flaglari tozalangan. Metadata o‘zgarsa yangi to‘liq tasdiq.','molrel molhold molreuse molmanual molcheck','Eskirgan Resume rad.','molbefore molclear molreuse molchanged molreplace')
guard('molreturn','Checkout open. Bosma faol, preflight yoki joriy head pause/detach bo‘lsa rad. Frozen/Completed run, stopped control/lifecycle, non-print yoki pending queue bo‘lsa hold yo‘q. Barcha candidate va queue scope qayta tekshiriladi.','molhold molret molhttp','QolipInUse, CheckoutNotReturnable yoki qayta lock.','molhold molrace molowned molagain')
guard('molrestore','Aynan checkout identity, mos oldingi yoki tanlangan cell. Bir xil joyga quantity qayta qo‘shiladi.','molret molstop','Xatoda butun TX rollback.','molcell molmismatch molfail molagain')
guard('molclose','Completed + owner yoki Frozen + (owner yoki reacquisition). Worker ref va lineage kodlar bo‘yicha open. Oldingi freeze marker borida yangi checkoutga qo‘l tegmaydi.','molstop molpersist molrel','Nomos yozuv 0.','molstop molleg moldownpg')
guard('molauto','Automatic enabled, training emas, method automatic, revision mos, set_id 1..512 bayt, fingerprint 64 lowercase hex. Tanlangan set fingerprint va policy commit vaqtida mos.','molpolicy molauto molppg molcheck','Disabled, policy changed yoki set changed.','molstale molaction molbind moltoggle')
guard('moladmin','AdminAccess va workspace manager, service actor admin yoki brigader. Ref bor.','molauto molpolicy','Forbidden.','molpolicy')
ent('mold_policy','Qolipni avtomatik tasdiqlash','singleton + revision','mini_qolip_start_settings','Readiness tasdiqlash huquqini ochadi. Material gate mustaqil.','molpsql molpolicy molppg molauto','Default off → enable → disable.','mold')
sts('mold_policy',"""manual automatic_confirmation_enabled=false.
enabled automatic_confirmation_enabled=true.""")
for a,t,desc in [('enable','enabled','Yoqish'),('disable','manual','O‘chirish')]:
    action('mold_policy',a,'*>'+t,desc,'molconfig','PUT settings.','moladmin','molauto molppg molpsql','FOR UPDATE. Qiymat farq qilsa revision+1.','mold',upd='Singleton enabled va actor.',hist='O‘zgarish uchun audit.',side='Eski tasdiq revision mos kelmaydi.',back='Qarama-qarshi PUT ham yangi revision.',flow='mold_policy',reverse=a=='disable')
cover('mold_policy.manual.enable mold_policy.enabled.disable',vsg='molpolicy moltoggle')
ent('checkout','Qolip berish va qaytarish','mini_qolip_checkouts.id × qolip_code','mini_qolip_checkouts, mini_qolip_locations','Fizik qarz tarixi. Qolip lock va joylashuv alohida.','molout molret molstop molpersist','Yangi ID → open → returned. Keyingi berish yangi ID.','mold worker session')
sts('checkout',"""none ID mavjud emas.||absence
open status=open, issued_to_ref saqlangan.
returned status=returned.|molret molstop|stored|IMPLEMENTED|Shu checkout yopildi.""")
for a,scope,trig,g,f in [('issue','mold','Qolipchi beradi','molstock','checkout'),('claim','queue','Start yoki qayta olishdagi checkout','molstock molset molowner','queue')]:
    action('checkout',a,'none>open',trig,scope,'Yaroqli worker va joydagi stock. '+('Bir dona.' if a=='claim' else 'Berilgan quantity.'),g,'molout molhttp molcat molcommit molcan','Advisory lock. Joy qoldig‘i kamayadi.','mold session worker',add='Checkout id va issue snapshot.',upd='Qolgan quantity.',delete='0 bo‘lsa location.',hist='issued_at, issued_by, issued_to.',side='Yangi checkoutli Start cancel checkpoint olmaydi.' if a=='claim' else 'O‘zi session ochmaydi.',back='Open checkout bo‘yicha return.',other='-',flow=f)
action('checkout','return','open>returned returned>D','Joyiga yoki tanlangan katakka qaytarish','mold','Checkout ochiq. Scope previewdan keyin qayta tekshiriladi.','molreturn molrestore','molhttp molret molhold molrel','CAS open → returned, tiklash va session release atomar.','session mold',upd='Checkout status, location qty, session.payload',add='Joy yo‘q bo‘lsa qayta yaratadi.',hist='Eski checkout, release vaqti, id va lineage.',side='Butun run seti bo‘shaydi, boshqa qarzlar avtomatik qaytmaydi. pg_notify.',back='Yangi checkout alohida ID.',other='-',deny='Ayni id ikkinchi marta return bo‘lmaydi.',reverse=True,flow='checkout')
action('checkout','stop','open>returned','Session Finish yoki Freeze','derived','Shu egaga tegishli ochiq kodlar.','molclose molrestore','molstop molpersist molrel','Worker va lineage bo‘yicha stockni transactionda tiklaydi.','mold session',upd='Checkout, joy. Frozen release flag va count.',hist='Checkout saqlanadi.',side='Downstream lineage o‘zi yetarli emas.',back='Unfreeze avtomatik qayta checkout qilmaydi.',other='-',flow='queue control decision')
cover('checkout.none.issue',vxag='molout molblock',ng='molid')
cover('checkout.none.claim',vx='molauto molmatch',ng='moltx molother')
cover('checkout.open.return',vrxh='molcell molret molrelease molhold',ng='molowned molagain molrace molmismatch')
cover('checkout.returned.return',nrd='molagain')
cover('checkout.open.stop',vxhd='molstop',ng='molfail moldownpg')
pair('molret','checkout.none.issue checkout.open.return')
ent('mold','Ishlab chiqarishdagi qolip','Normallashgan qolip_code va tanlangan set, session_id','mini_qolip_product_specs, locations, checkouts va session.payload_json','Ishlatish huquqi o‘qi. Stock, berish, saqlash, rework va mileage alohida.','molcat molcheck molrel molout molreuse','Katalog → bo‘sh → band → release yoki tugash. Qaytib olgach yangi/replacement set.','checkout session output mold_policy mold_storage rework mileage')
sts('mold',"""absent Aktiv spec/legacy yo‘q.|molcat|absence
available Katalog kodi, effective run lock yo‘q. Joyli, checkoutli yoki faqat spec. Storage va rework qo‘shimcha guard.|molcat molcheck|derived
claimed Ochiq sessionda qolip kodi va qolip_lock_owner=true.|molcheck molout moltrigger|derived""")
facet('mold','physical','available claimed','Open checkout yoki musbat location mavjud.','Worker va stock yo‘li. Bir vaqtning o‘zida ikkalasi bo‘lsa Start rad.','molcat molcheck','molself molother')
facet('mold','legacy','available','Spec bo‘lmay, legacy location yoki open checkout orqali ko‘rinadi.','Katalogdagi ko‘rinish scan yaroqliligini isbotlamaydi.','molcat molsvc')
facet('session','tooling','paused roll_detached frozen','qolip_released_on_return, qolip_released_on_freeze yoki print_transfer_setup_required.','Resumeda qayta olish. Tarixiy kodlar saqlanib, resursdagi mavjudlik tozalanadi.','molrel molreuse molhold','molclear molreplace')
action('mold','save','absent>available available>=','Katalogga saqlash','mold','Yangi yoki tahrir. Productga spec yoki mos location.','molcatalog','molapi molcat molsvc molloc','Spec assignment va saqlash.','mold_storage',add='Yangi bo‘lsa spec.',upd='Tahrirda identity va bog‘lanishlar.',hist='Lookup joriy nom bilan, tarixiy output mustaqil.',flow='mold_catalog')
guard('molcatalog','Warehouse access. Normallashgan spec va kod, set hamda product identity. Storage trigger va ochiq berish cheklovi.','molapi molw molcat moltrigger','Conflict yoki scope xatosi.','moldelete molrename')
for a,desc,extra in [('scan','Skan bilan tasdiqlash',''),('automatic','Avtomatik tasdiq',' molauto')]:
    action('mold',a,'available>claimed claimed>D',desc+' va Start','queue','Boshqa claim yo‘q, kerakli to‘plam to‘liq.','molset molowner queue_tools'+extra,'molmanual molauto molcheck molcommit molflow molout','Set snapshot va owner sessionga biriktiriladi.','session checkout mold_storage',add='Zarur bo‘lsa checkout.',upd='session lineage va resources.',hist='Haqiqiy kodlar va to‘plam dalili.',side='Boshqa session locklana olmaydi.',back='Stop yoki shartli physical return.',deny='Boshqa aktiv owner shu kodni allaqachon olgan.',other='-',flow='mold_validate queue')
action('mold','validate','available>= claimed>D','Boshqa order uchun scan yoki readiness','queue','Qolip tekshirish, mutatsiya yo‘q.','molset molowner','molval molauto molmanual','Read-only.',side='Scan/readiness natijasi amal vaqtidagi yakuniy lock emas.',other='-',deny='Ayni kodni boshqa order uchun ijobiy tasdiqlashga active lock xalal beradi. Readiness bandlikni ham qaytarishi mumkin.',flow='mold_validate')
action('mold','release','claimed>available','Finish yoki haqiqiy Freeze','derived','Owner session stopped.','molclose','molpersist molstop molrel molcheck','Effective lock tugaydi. Completed payload lineage o‘chirilmaydi.','checkout session',upd='Status, freeze marker yoki checkout restore.',hist='Kodni avvalgi outputda saqlaydi.',back='Reopen avtomatik oldingi checkoutni ochmaydi.',other='-',flow='queue decision control')
action('mold','physical','claimed>available','Qo‘lda fizik qaytarish','mold','Nomzod paused yoki detached session hold qilmayapti.','molreturn molrestore','molhold molret molrel','Sessionga release marker, QR resources clear.','session checkout',upd='Barcha qaytargan sessionlarning ownership flagi.',hist='Eski set va checkout id.',side='Bitta kod qaytsa ham to‘liq set qaytadan kerak.',back='To‘liq qayta olish.',other='-',reverse=True,flow='checkout')
action('mold','reacquire','available>claimed','Resume uchun qayta olish','queue','Release yoki transferdan so‘ng.','molset molowner molreget','molhold molrel molcat molcommit molmanual molreuse','Lock va actual set qayta o‘rnatiladi.','checkout session output',add='Kerak bo‘lsa yangi checkout.',upd='Session payload va QR resources.',hist='Oldingi chiqish eski setni saqlaydi.',other='-',flow='queue mold_validate')
action('mold','hold','claimed>=','Oddiy Pause, Detach yoki Resume','queue','Release flag yo‘q.','queue_tools','molcheck molout molrel','Lock status active, paused yoki roll_detached owner bilan effective.','session',hist='Lineage qoldiriladi.',other='-',flow='queue')
cover('mold.available.scan',vxa='molsolo molmatch',ng='molreq molwrong molother')
cover('mold.claimed.scan',ng='molsolo')
cover('mold.available.automatic',vxa='molauto molalt molcommon',ng='molstale moloff molmat molbind molre')
cover('mold.claimed.automatic',ng='molbusy')
cover('mold.available.validate',v='molauto molle',ng='molmiss')
cover('mold.claimed.physical',vrxh='molrelease',ng='molowned')
cover('mold.claimed.release',vx='freezemold molstop molreplace')
cover('mold.available.reacquire',vsxh='molclear molreplace',ng='molbefore')
pair('molreplace','mold.claimed.release mold.available.reacquire')
link('mold','session','Start / Resume','Qolip owner va tasdiq. Reacquire bo‘lmasa release marker bilan Resume rad.','molcommit molhold molcheck','molclear molreplace')
link('session','checkout','Freeze / Complete','Faqat mos ochiq qarz qaytadi. Finish bilan Freeze marker va retry guardi bir xil emas.','molstop molpersist','molstop moldownpg')
link('checkout','session','Physical return','Queue boshidagi bosma pause bloklaydi. Ruxsat bo‘lsa resurslar bo‘shaydi.','molhold molrel','molrelease molhold')
link('mold','output','Downstream','Lineage tarixi ko‘chadi. Qolip ownership avtomatik downstreamga o‘tmaydi.','molrel molpersist molstop','moldown moldownpg')
inv('mold','Band bo‘lgan bir kodni boshqa production sessionga berish va rework bilan birga ish boshlash bloklanadi. Katalog-only yo‘li fizik joyni aylanib o‘tmasligi kerak.','mold session checkout rework','mold.*.scan mold.*.automatic mold.*.reacquire checkout.*.claim','Advisory lock, scope va commit tekshiruvi.','Reacquisition preview va commitda katalog-only mezon turlicha.','molcat molcheck molcommit molhold molval','molbusy molre molbind molother molcheck','Manual validate katalog-only → Resume bilan juft tekshiruv.')
inv('molreturn','Qolip qaytgach paused session eski tasdiq bilan chiqmasligi va ikkinchi marta stock tiklanmasligi kerak.','checkout session mold','checkout.*.return checkout.*.stop mold.*.physical mold.*.reacquire','CAS open, apparatus/order/code lock, PG validate_returned_qolip_resume_tx.','Boshqa kod checkouti ochiq qolsa ham to‘liq set zarur.','molhold molret molrel molstop','molclear molrelease molagain molbefore molrace','Bir to‘plamning qolgan checkoutlari boshqa xodimga o‘tganda.')
rev('mold','Checkout joyni kamaytiradi. Session tegishli kodlarni lock qiladi.','Return oldingi yoki tanlangan cellga. Stop avtomatik qaytarishida worker va kod kesishmasi.','Checkout tarixi, session lineage, output.','Active print va queue head pause blok. Frozen yoki navbatdan surilganida release bo‘lishi mumkin.','Returned id rad, takroriy Freeze avvalgi markerga qaraydi.','molret molhold molpersist molstop molrel','molret molhold molagain molstop')
scenario('tool','Qolip → Freeze → replacement bilan Resume','mold.available.scan mold.claimed.release mold.available.reacquire','Faqat ruxsatli to‘liq mos to‘plam. Release oldingi ishni o‘chirmaydi.','Eski outputda asl kodlar.','Yangi actual set bilan ishlash.','molrel molreuse molcheck molcommit',partial='molreplace freezemold',gap='Unfreeze, scan va output attributionni real PGda birgalikda tekshirish.',loop=True)
finding('mold_validate','P1','Katalog-only qolipni Resume oldidan tekshirishda turli talab','Release bo‘lgan bosmada location va open checkout yo‘q. Boshqa talablar mos.','Bir kodli qolip-validate reacquisitionda CheckoutRequired qaytaradi. Queue tayyorlash prepare_qolip_code_for_order_start va PG validate_reacquired_qolip_checkouts_tx catalog-only yo‘lini qabul qiladi.','PG testida automatic resume katalogga ruxsat beradi. Manual uchun alohida talab borligi noma’lum.','QR orqali qo‘lda qayta tasdiqlash va automatic yo‘li farq qiladi.','molval molcat molmanual molcheck molreuse','molcheck molslash')
spec('mold_validate','Print job qayta olish talabida, faqat katalogdagi mos spec, location va ochiq checkout yo‘q.','Bitta kodni validate qilish, o‘sha kod va to‘liq set bilan bevosita Resume, avtomatik confirm variantini solishtirish.','CheckoutRequired va PG catalog-only sharti alohida assertion. Haqiqiy checkout o‘ylab yaratilmasin.','mold.available.validate mold.available.reacquire','molval molcat molmanual molcheck')
question('mold','Fizik checkouti bo‘lmagan katalog qolipi qo‘lda qayta tasdiqlanganda ham avtomatik Resume kabi o‘tishi kerakmi?','Scan orqali qayta kirish.','molval molcat molcheck')
