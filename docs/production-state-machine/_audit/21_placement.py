ref('mvddl','g:29',(36,57),(162,181),(200,253),(305,353),(363,375))
ref('mvtype','l:inventory_movements_parts/part_01','InventoryAssetKind','InventoryLocationKind','InventoryTransferStatus','InventoryStockUse','delivery_receipt_payload','can_manage_warehouse','manages_transfer_internally')
ref('mvsvc','l:inventory_movements_parts/part_02','relocate','relocate_batch','return_to_warehouses_batch','create_transfer','transfer_action','normalize_asset_selectors')
ref('mvmem','l:inventory_movements_impl_parts/part_02','create_transfer','transfer_action')
ref('mvapi','a:admin/system/inventory_movements','inventory_relocations','inventory_relocations_batch','inventory_returns_batch','inventory_transfers','inventory_transfer_action','inventory_actor','require_inventory_access','inventory_actor_for_principal')
ref('mvasset','b:postgres_inventory_movements_parts/part_01','lock_asset_tx','ensure_asset_available')
ref('moveraw','b:postgres_inventory_movements_parts/part_02','ensure_transfer_assets_tx','ensure_raw_material_destination_scope_tx','reserve_asset_tx','release_transfer_assets_tx','dispatch_transfer_assets_tx','receive_transfer_assets_tx','insert_raw_material_transfer_events_tx','ensure_qolip_receive_block_tx')
ref('moveid','b:postgres_inventory_movements_parts/part_03','advisory_idempotency_lock','transfer_action_identity_tx','action_already_applied','transfer_matches_create_request')
ref('movepg','b:postgres_inventory_movements_impl_parts/part_01','raw_material_state_placements','relocate',(191,226),(237,251),(282,298),'relocate_batch','relocate_batch_assets_tx')
ref('mvnew','b:postgres_inventory_movements_impl_parts/part_02','return_to_warehouses_batch','create_transfer','create_transfer_in_scope_tx')
ref('mvstep','b:postgres_inventory_movements_impl_parts/part_03','transfer_action',(13,98),(108,167))
group('l:inventory_movements_inline_tests',"""istate 29 Faqat so‘ralgan state stock placement.
iblock 116 State dagi asset qaytguncha transfer rad.
isame 249 Bir xil ombor case bilan ham rad.
iatom 279 Bitta yaroqsiz asset butun relocationni to‘xtatadi.
ireturn 387 Har bir aktiv o‘z omboriga qaytadi.
icross 487 Relocate custodyni o‘zgartirmaydi.
iboth 541 Transfer ikki taraf va summa.
ilost 658 Rezerv identity yo‘qolsa approve atomar rad.
ifast 813 Ikki ombor bir xodimda darhol received.
irej 900 Reject rezervni bo‘shatadi va kalit actionga bog‘liq.""",'memory')
httptests('material_start_receipt',"""idin 151 Active intake oldidan staging.
idel 332 Yetkazuvchi filter, ikki request bir qabul, Start scan.
idelno 452 Tayinlovsiz worker yoki noto‘g‘ri barcode rad.
ifreeze 493 Freeze bo‘lgach receipt blok.
idelrole 553 Yetkazuvchi permission qayta tekshiriladi.""")
httptests('inventory_movements',"""iprep 16 Tayyorlov warehouse scope raw transfer.
iapi 100 Ikki tomonli transfer.""")
pgtests('inventory_movements',"""imove 114 Commit va relocation retry.
iprec 360 Oltita kasr belgisi bilan transfer.""")
role('mover','Ombor ko‘chirish vakolatli ijrochi','InventoryMovementManage. Bu relocation va batch return uchun TayyorlovMasteri rad.','Admin yoki custody warehouse tayinlangan.','State location orqali bog‘lanadi.','Available, transfer bo‘sh, positive qty.','mvapi mvasset mvtype')
role('deliver','Aparatchi yoki admin workspace','ApparatusQueueManage va operator yoki admin scope','Actor qabul qiluvchi. Delivered_by faqat ruxsatli manbadan tanlanadi.','Operatorga aynan tayinlangan ID.','Order-apparatga assigned yagona raw QR.','rawdelivery movepg')
role('inventory','Ta’minotchi yoki ruxsatli mas’ul. Tayyorlov masteri faqat raw material.','InventoryMovementManage yoki TayyorlovMasteri uchun PreparationAccess','Create/dispatch/cancel source. Approve/reject/receive destination. Admin access va ikki real assignment farqlanadi.','Transfer to‘g‘ridan-to‘g‘ri ishga olmaydi.','Source location, target scope va transfer lines.','mvapi mvtype mvsvc mvnew mvstep')
guard('move','Available, qty_units>0, transfer yo‘q, target active. Boshqa custody warehousega relocate yo‘q. Batch atomar, selectorlar takrorsiz, kalit talab etiladi.','mvsvc mvasset movepg mvnew','CrossWarehouseRelocation, AssetUnavailable yoki IdempotencyConflict.','iatom imove icross')
guard('delivery','Assignment va barcode mos, order frozen/freeze_requested emas. ScanRequired Start ruxsatli yoki yoqilgan intake va group mos. execution_status=compatible. Faol State joyi va tasdiqlangan deliverer, idempotency_key.','rawdelivery raweligible movepg','Queue, scope, stock, role yoki en xatosi.','idel idin idelno ifreeze idelrole')
guard('move_new','Ikki boshqa ombor. Destinationda assignment bor. Available va source warehouse placement. Tayyorlov elementi uchun active warehouse scope yoki scope bo‘lmasa mos legacy.','mvsvc mvnew moveraw mvasset','SameWarehouse / DestinationWarehouseUnassigned / AssetNotInSourceWarehouse.','isame iblock iprep')
guard('move_both','Bitta actor aynan ikkala omborga tayinlangan. Admin bo‘lishning o‘zi bu tekshiruvdan o‘tkazmaydi.','mvtype mvnew mvstep','Aks holda ikki tomonli acceptance.','ifast iboth')
guard('move_step','Tegishli taraf, ID va yangi yoki o‘z actioniga mos kalit. Holat predicate, har asset uchun transfer ID, miqdor va status tekshiriladi. Replay tekshiruvi yangi holat qoidasidan avval.','mvstep moveid moveraw','InvalidTransition, IdempotencyConflict, WarehouseForbidden.','irej ilost iboth iapi')
ent('placement','Materialning ishlab chiqarish joyi','asset_kind + asset_ref','mini_inventory_placements.version, mini_inventory_locations, mini_inventory_movement_events','Custody warehouse va fizik joy mustaqil. Birinchisi transfer bilan, ikkinchisi relocation bilan o‘zgaradi.','mvtype mvddl mvasset movepg','Warehouse → State → omborga qaytish yoki State almashtirish. Transfer alohida.','material shipment session link_request mold')
sts('placement',"""warehouse Location kind=warehouse yoki placement yo‘q va ombor default.|mvasset|derived
state kind=state. Factory location mavjud.|mvddl|stored
transit kind=transit DDL va parserda. Oddiy dispatch ushbu placementni yozishi tasdiqlanmadi.|mvtype mvddl moveraw|schema|UNKNOWN""")
facet('placement','assigned','state','Joy active va mini_factory_location_apparatus_links ayni apparatus_id','QR staging yoki worker tanloviga nomzod. Yaroqlilik qo‘shimcha.','rawdelivery rawread mreqpg','istate idel')
facet('placement','attributed','state','relocated payload.delivered_by va received_by bor','Qabulchi actor va yetkazuvchi dalili alohida, stock sarflanmaydi.','movepg mvtype','idel')
for a,target,trig in [('stage','state','State joyiga ko‘chirish'),('shelve','warehouse','O‘z warehouse joyiga ko‘chirish')]:
    action('placement',a,'warehouse,state>'+target,trig,'mover','Bitta yoki batch, source va target tekshirilgan.','move','mvapi mvsvc movepg mvasset','Placement upsert, version +1.','material link_request',add='relocated audit',upd='Joy va updated_by',hist='from/to, actor, qty, idempotency key',side='Production live. Eski version eskiradi.',back='Yangi qonuniy relocation, eski version qaytmaydi.',flow='relocate',reverse=a=='shelve')
action('placement','deliver','warehouse,state>state','Apparatda yetkazilganini qayd etish','deliver','Start yoki intake oldidan ayni apparatga.','delivery','rawdelivery movepg raweligible','relocate va delivery_received, delta 0.','session material allocation',add='Ikki audit',upd='Placement va version',hist='Received_by, delivered_by va order.',side='Live va warehouse notify. Alohida scan/intake kerak.',back='Bo‘sh stockni qaytarish mumkin, audit qoladi.',flow='delivery',replay='Key, asset, destination va attribution payload mos bo‘lsa fetch.')
action('placement','return','state>warehouse','Batch qaytarish','mover','Har biri State va erkin, har asset o‘zining omboriga.','move','mvapi mvnew mvasset','Har placement o‘z warehouse joyiga.','material allocation',add='Har qator returned_to_warehouse',upd='Placement va version',hist='Idempotency asosiy kaliti va index',flow='move_return',reverse=True,other='D',deny='Yangi return faqat State manbasidan.',back='Qayta staging alohida.')
ent('shipment','Ishlab chiqarish zaxirasining omborlararo transferi','transfer_id va lines, idempotency_key','mini_inventory_transfers, lines, actions, movement_events','Xomashyo, qolip yoki tayyor mahsulot bandligini o‘zgartiradigan chegara.','mvddl mvtype mvnew mvstep moveraw','Requested → approved → in_transit → received. Reject yoki erta cancel. Ichki transfer bitta commit.','material placement mold stock')
sts('shipment',"""none Yangi transfer yo‘q.|mvnew|absence
requested status=requested, lines rezervda.
approved status=approved. Jo‘natish kutiladi.
in_transit status=in_transit. Raw stock reserved qoladi.
received status=received, yangi custody.|moveraw mvstep|stored|IMPLEMENTED|Hujjat yakuniy.
rejected status=rejected, bandlik yechilgan.|mvstep moveraw|stored|IMPLEMENTED|Hujjat yakuniy.
cancelled status=cancelled, bandlik yechilgan.|mvstep moveraw|stored|IMPLEMENTED|Hujjat yakuniy.""")
ref('mvprojection','b:postgres_inventory_movements_parts/part_01','inventory_asset_projection',(21,45))
for k,cause in [('preparation_input','seriyo_groups da'),('prepared_roll','Receipt, gscale_simple tayyorlov kirimi yoki kesish tugagan output va seriyo emas'),('other','Avvalgi ikki shart bajarilmadi')]:
    facet('material',k,'available reserved on_paddon in_use consumed',cause,'Inventory projection stock_use='+k+'.','mvprojection mvtype')
for a,trigger,source,dest in [('request','Yangi transfer','none','requested'),('approve','Qabul tomoni tasdiqlaydi','requested','approved'),('dispatch','Jo‘natuvchi chiqaradi','approved','in_transit'),('receive','Qabul qiladi','in_transit','received'),('cancel','Jo‘natuvchi qaytaradi','requested,approved','cancelled'),('reject','Qabul tomoni rad etadi','requested','rejected')]:
    new=a=='request'
    rest=a in ('cancel','reject')
    for internal in ([False,True] if a in ('request','approve','dispatch') else [False]):
        final='received' if internal else dest
        action('shipment',a+('_both' if internal else ''),source+'>'+final,trigger+(' va ichki yakun' if internal else ''),'inventory',('Ikkala tomonga biriktirilgan.' if internal else 'Oddiy ikki taraf yo‘li.')+' Yangi amal. Takroriy ack alohida.',('move_new' if new else 'move_step')+(' move_both' if internal else ''),'mvapi mvsvc mvtype mvnew mvstep moveraw moveid',
            'Transfer '+final+'. '+('Custody va placement destinationga, rezerv bo‘shaydi.' if final=='received' else 'Stock rezerv bo‘shaydi, manba saqlanadi.' if rest else 'Aktivlar transfer ID bilan band.'),'material placement mold stock',add='Transfer va lines, stage events' if new else 'Action identity va movement_events',upd='Transfer status, tegishli stock va zarur bo‘lsa placement.',hist='Actor va sana. Ichki yo‘lda approve/dispatch/receive ham bir commitda.',side='Tashqi yo‘lda chat outbox.',back='Yangi teskari transfer kerak.' if final=='received' else 'Yangi so‘rov.' if rest else 'Dispatchgacha Cancel. Requested da Reject ham mumkin.',flow='shipment' if new else 'shipment_action',other='-' if new else 'D',deny='Yangi amal uchun kerakli oldingi status yo‘q. Avval bajarilgan bosqich uchun alohida ACK qoidasi ustun.',reverse=rest,replay='Amal kaliti mos, yoki action_already_applied bo‘lsa qayta mutatsiya yo‘q.')
for a,src in [('approve','approved,in_transit,received'),('dispatch','in_transit,received'),('receive','received'),('cancel','cancelled'),('reject','rejected')]:
    action('shipment','ack_'+a,src+'>=','Oldin bajarilgan '+a+' ni takrorlash','inventory','Ayni ID, to‘g‘ri tomon, no-conflict key.','move_step','mvstep moveid','Joriy hujjatni yuklaydi.','material',add='Yangi kalit bo‘lsa action identity xolos',flow='shipment_action',other='-')
    for s in src.split(','):
        for suffix in (['','_both'] if a in ('approve','dispatch') else ['']):
            r=rows[tid('shipment',s,a+suffix)]
            r.update(verdict='NOT_APPLICABLE',target=None,precondition='Bu holatda yangi bosqich yo‘q. Replay uchun ACK-'+a.upper()+'.')
            for k in ['created','updated','deleted','history','journal','database','side_effects','reversal']:r[k]='—'
action('material','reserve','available>reserved','Ikki tarafli transfer ochish','inventory','Raw stock jismonan source omborda.','move_new','mvnew moveraw mvasset','Transfer ID va reserved.','shipment placement',upd='Stock status, payload',hist='Transfer request',flow='shipment',other='D',deny='Yangi transferga available va erkin stock kerak.',back='Qabulgacha cancel yoki reject holatga qarab.')
action('material','dispatch','reserved>=','Transfer in_transit','inventory','Tashqi transfer approved, source dispatch.','move_step','mvstep moveraw','Raw status reserved qoladi.','shipment',upd='Transfer status',hist='dispatch',flow='shipment_action',other='-',back='Qabul qilish kerak, cancel yo‘q.')
for a,b,f in [('arrive','Receive, yangi ombor','shipment_action'),('release','Reject yoki Cancel, avvalgi ombor','shipment_action'),('internal','Ichki transfer','shipment')]:
    action('material',a,'available>=' if a=='internal' else 'reserved>available',b,'inventory','Tegishli transfer, aynan shu stock va miqdor.','move_new move_both' if a=='internal' else 'move_step','mvnew mvstep moveraw','Transfer ID yechiladi. '+('Avvalgi joy.' if a=='release' else 'Destination, qty saqlanadi.'),'shipment placement',upd='Stock va zarur bo‘lsa placement',hist='Release movement.' if a=='release' else 'Transfer out/in, −qty va +qty.',flow=f,reverse=a=='release',other='-')
cover('placement.warehouse.stage',vx='iblock imove',ng='iatom',d='imove')
cover('placement.state.return',vxr='ireturn')
cover('placement.warehouse.shelve',ng='icross')
cover('placement.warehouse.deliver',vxad='idel',va='idin',ng='idelno ifreeze idelrole')
cover('shipment.none.request shipment.requested.approve shipment.approved.dispatch shipment.in_transit.receive',vsx='iboth',a='iapi')
cover('shipment.none.request',ng='isame iblock')
cover('shipment.none.request_both',vx='ifast iprec')
cover('shipment.requested.approve',ng='ilost')
cover('shipment.requested.reject',vrx='irej')
cover('material.available.internal',vx='iprec')
pair('iboth','shipment.none.request shipment.requested.approve shipment.approved.dispatch shipment.in_transit.receive')
pair('irej','shipment.none.request shipment.requested.reject')
inv('custody','Oddiy relocate custody va miqdorni saqlaydi. Davlat yoki sex joyidan qaytish har bir aktivning o‘z omboriga.','placement shipment material','placement.*.stage placement.*.shelve placement.*.return placement.*.deliver shipment.none.request','FOR UPDATE, version va warehouse ID.','Assignment saqlanib jismoniy joy o‘zgarganda UI eski stagingga tayanishi.','movepg mvnew mvasset','icross iblock ireturn imove','Oldingi deliverydan keyin return, eski placement bilan worker commit rad.')
inv('ship_qty','Transfer ichidagi ID va miqdor o‘zgarmaydi. Qabul tomoniga o‘tganda ikki ledger harakati yig‘indisi 0.','shipment material placement','shipment.*.receive shipment.none.request_both shipment.approved.dispatch material.*.arrive','Linega mos qty_units va transfer_id, matched update.','DBda identity yo‘qolganda barcha chegarada xato. Memorydagi status boshqacha.','mvstep moveraw mvmem','iboth ilost iprec ifast','PGda raw dispatch paytida reserved va ikkala delta.')
link('shipment','material','Request, Dispatch, Receive','PG reserved → reserved → available. Warehouse faqat received.','mvnew mvstep moveraw','iprec')
link('shipment','stock','Finished goods qatnashsa','transfer_reserved → in_transit → available. Savdo auditdan tashqari.','moveraw mvddl')
link('shipment','mold','Transfer','Status o‘rniga inventory_transfer_id band qiladi.','mvddl moveraw','iboth')
link('placement','allocation','Yetkazish','Barcode stagingga kiradi, assignment o‘zgarmaydi.','movepg rawdelivery rawread','idel')
rev('physical','Relocate joyni, transfer custody va stockni o‘zgartiradi.','Batch return faqat State → o‘z warehouse. Transfer cancel requested/approved, reject faqat requested.','Audit, eski actor va ketma-ket oshgan version qoladi.','Ishga olingan asset ko‘chmaydi. In_transitdan cancel yo‘q, Received uchun yangi transfer.','Ayni action key yoki avval bajarilgan action holati ACK. Boshqa action shu keyda rad.','moveid mvstep mvnew movepg','ireturn irej imove')
finding('transfer_memory','P2','Transfer testi va PostgreSQLda raw status qiymatlari farqli','Xomashyoni boshqa omborga so‘rash → Dispatch.','Memory generic transfer_reserved → in_transit. PG raw uchun ikkala bosqichda reserved, in_transit faqat transfer hujjatida.','API taraflari transfer va asset statusini farqlashi zarur. PG qiymati DDL bilan mos.','Memory bo‘yicha consumer testi PG qiymati uchun kafolat bermaydi.','mvmem moveraw rawddl2 mvstep','iboth irej iprec')
spec('ship_raw','Tashqi raw transfer requested.','Approve, dispatch, receive, qayta receive.','PG raw status navbati reserved, reserved, available. Ayni stock, transfer kaliti yechiladi, bir juft ledger.','shipment.requested.approve shipment.approved.dispatch shipment.in_transit.receive shipment.received.ack_receive','moveraw mvstep moveid')
