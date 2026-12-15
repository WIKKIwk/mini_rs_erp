ref('move','c:catalog/service_parts/validate_and_normalize_map_apparatus','move_apparatus','move_apparatus_batch','persist_pending_move_maps','move_allowed_by_id')
ref('moveguard','c:transfer/service','ensure_normal_map_move_is_pending','transfer_record_matches_request',(22,102),(296,356))
ref('movedb','b:postgres_production_map_parts/maps','put_maps_with_sequences')
ref('transferdb','p:transfer/helpers','commit_apparatus_transfer','transfer_queue_state_tx',(197,270))
ref('transguard','p:transfer/helpers_parts/verify_transfer_preconditions','verify_transfer_preconditions',(68,107),(130,168))
ref('printmove','c:transfer/printing','select_target')
ref('printcap','c:pechat/implementation','reroute_compatible','reroute_order_compatible','apparatus_profile_can_handle_order')
ref('seqhttp','a:admin/production_maps_parts/part_02','production_map_sequence',(263,341))
ref('seqmove','c:sequence_move','validate','from_visible','version','apply','compute_canonical_sequence_delta','move_apparatus_sequence')
ref('seqbase','q:service_parts/apparatus_sequences','save_apparatus_sequence','set_apparatus_sequence','effective_apparatus_sequences_for_visible')
ref('barrier','q:support_parts/nearest_allowed_sequence','nearest_allowed_sequence','validate_active_sequence_barrier')
ref('seqdb','p:sequence_move','commit_once',(74,92),(146,214))
group('c:tests/queue_reorder',"""seqbar 31 Pending, paused va running barrierlar.
seqold 75 Legacy paused reorder state ga tegmaydi.
seqclamp 93 Bir necha barrier orasida eng yaqin mumkin joy.
seqhide 130 Yashirin orderlar saqlanadi va noto‘g‘ri input yozilmaydi.
seqtrial 160 Running va passed sinov boshqa orderga umumiy taqiq emas.
seqfr 237 Frozen qayta aralashmaydi.
seqretry 286 Retry keyingi ko‘chishni ortga olmaydi.
seqrace 320 Ikki client, bir xil version, yagona natija.
seqscope 338 Boshqa uskuna versiyaga ta’sir qilmaydi, freeze va Start ta’sir qiladi.
seqanchor 366 Self anchor va noaniq anchor rad.
seqprop 402 Generativ testda o‘zgarmagan a’zolar saqlanadi.""",'memory')
group('c:tests/pending_move',"""moveok 116 Boshqa orderning live holdi pending move ni bloklamaydi.
movetail 159 Targetning oxiriga qo‘shiladi.
movebatch 173 O‘z holdi va batch atomarligi.
movebad 206 Boshlangan, paused, frozen va completed rad.
movelive 227 Queue yozuvi yo‘q bo‘lsa ham live run rad.
movestale 256 Eskirgan queue da xarita va tartib o‘zgarmaydi.""",'memory')
group('c:pechat/implementation_tests',"""moveprof 5 Print profile va flexo capacity.
movecolour 100 Rang stansiyasi cheklovi.
move78 207 7 dan mos 8 rangga o‘tish.""")
ent('sequence','Uskunadagi navbat tartibi','canonical_apparatus_id, order_id a’zoligi va version','mini_queue_sequences.order_ids va revision, mini_queue_reorder_commands, mini_queue_events','Visible ro‘yxat saqlangan tartib va yangi a’zolardan quriladi. Frozenlar chiqariladi. Version effective membership, holat va barrierlardan hisoblanadi.','qseq seqbase seqmove seqdb','Visible bo‘lish → qayta tartib, hold bilan yashirish va yechilganda qayta qo‘shish. Boshqa apparatga ko‘chirish ikki ro‘yxatga ta’sir qiladi.','queue control routing map')
sts('sequence',"""outside Shu uskuna uchun visible IDlar ichida emas.
listed Visible va hold bilan chiqarilmagan. Saqlangan pozitsiya yo‘q bo‘lsa effective tartib qo‘shadi.
hidden Visible mapda bor, ammo frozen ro‘yxati yoki shu queue frozen sababli chiqarilgan.""",'seqmove qseq seqbase','derived')
facet('sequence','barrier','listed','in_progress yoki print_preflight','Faol order keyinga surilmaydi va undan keyingi orderlar oldiga o‘tmaydi. Paused barrier emas.','barrier qstat','seqbar seqclamp')
facet('sequence','head','listed','first_actionable_order_id joriy ID','Strict Start yoki Resume ga ta’sir qiladi. Delete blokidagi literal first bilan aynan bir xil emas.','qseq controlsvc','qfirst delhead')
guard('seq_change','Canonical apparat, order, kamida bir va ko‘pi bilan 200 bayt key, 64 hex expected_version. before yoki after yoki oxiri. O‘ziga emas. Frozen yoki eski versiya rad.','seqmove seqdb','QueueReorderInvalid / Conflict / Frozen','seqfr seqanchor seqscope seqrace')
guard('seq_barrier','Faqat tanlangan a’zo ko‘chadi. Aktivlarni orqaga surmaydigan eng yaqin uyaga clamp qilinadi. Legacy butun ro‘yxat uchun hold cheklovi kuchliroq.','barrier seqbase seqmove','QueueReorderBlocked yoki adjusted=true','seqbar seqclamp seqhide seqold seqtrial')
action('sequence','show','outside>listed','Map release yoki targetga o‘tish','derived','Visible map, mos stansiya, global freeze yo‘q.','queue_scope','qseq seqbase seqmove movedb','Effective ro‘yxatga kiradi.','map routing',upd='Move bo‘lsa target queue sequence',side='Tartib versiyasi o‘zgarishi mumkin.',flow='move create',other='-')
action('sequence','move','listed>=','Sequence POST','mgr','Bitta order va nishon. Qolganlari joyiga nisbatan saqlanadi.','seq_change seq_barrier','seqhttp seqmove seqdb barrier','Order IDs, revision va operationning base_version → version zanjiri. O‘zgarishsiz holda faqat receipt.','queue',add='mini_queue_reorder_commands, o‘zgarsa mini_queue_events',upd='mini_queue_sequences',hist='Actor va canonical ID bo‘yicha retry',side='Real o‘zgarishda PG notify, minimal javob yoki to‘liq order_ids.',flow='sequence',other='D',deny='Member emas yoki frozen. Anchor va moved ikkalasi ham ro‘yxatda bo‘lishi kerak.',back='Yangi version va yangi buyruq bilan qayta tartib.',replay='Actor + apparat + key ostida aynan bir payload bo‘lsa saqlangan natija. Boshqa payload conflict.')
action('sequence','legacy','listed>=','Sequence PUT','mgr','moved_order_id bilan closest legal slot, usiz ro‘yxat. Full save uchun live preflight bo‘lmasin.','seq_barrier','seqbase seqhttp barrier','Tartibni saqlaydi.','queue',upd='mini_queue_sequences',hist='POST command bilan bir xil retry kontrakti deb olinmaydi.',flow='sequence',other='?',back='Yangi tartib yuboriladi.')
action('sequence','hide','listed>hidden','Hold tegishli navbatni muzlatdi','derived','Bu occurrence apparat projectionini ham muzlatdi.','ctrl_scope','seqmove qpermit qseq ctrfreeze','Visible dan chiqariladi.','queue control',upd='Effective yoki stored sequence',flow='control queue',other='-')
action('sequence','restore','hidden>listed','Tegishli unfreeze yoki pending stop cancel','derived','Shu apparatga boshqa lokal hold qolmagan.','ctrl_release','seqmove ctrrestore ctrfreeze','Requeued ish oxiriga kiradi.','queue session',upd='Tartib va requeued_at_tail',flow='control',other='-',reverse=True)
action('sequence','remove','listed>outside','Manbadan ko‘chirish yoki ruxsatli delete','derived','Map endi shu source ro‘yxatida qatnashmaydi.','','move movedb transferdb delmap','ID source dan olinadi.','routing map queue',upd='Saqlangan tartib',flow='move transfer control',other='-')
cover('sequence.outside.show sequence.listed.remove',vx='movetail qtransfer')
cover('sequence.listed.move',vsxdh='seqretry',ngb='seqrace seqanchor seqscope')
cover('sequence.hidden.move',n='seqfr')
cover('sequence.listed.legacy',vx='seqbar seqold seqclamp seqtrial seqprop',ng='seqhide')
cover('sequence.listed.hide',vx='seqfr')
cover('sequence.hidden.restore',vrx='freezep')
pair('seqretry','sequence.listed.move sequence.listed.move')
inv('sequence','Boshqa a’zolar o‘zaro tartibi va faol order barrieri buzilmaydi.','sequence queue machine','sequence.*.move sequence.*.legacy','validate_active_sequence_barrier, nearest_allowed_sequence, expected_version va PG receipt.','Storage va visible farqi, ikki parallel tahrir, passed hold.','seqmove seqbase barrier seqdb','seqclamp seqprop seqrace seqhide seqretry','Legacy PUT va POSTni ikki clientda poygalashtirish.')

ref('moveassign','c:catalog/service_parts/validate_and_normalize_map_apparatus','reassign_alternative_apparatus_assignment_by_id','reassign_apparatus_nodes_by_id')
ent('routing','Bosqichning apparatga tayinlanishi','order_id × stage_node_id yoki alternative_group_id','mini_production_maps.map_json.nodes, alternative_assigned_apparatus_id, mini_apparatus_order_transfers','Bosma alternativlar eksklyuziv. Boshqa operatsiyalarda nomzodlar birga ishlashi mumkin. Ushbu proyeksiya joriy occurrence uchun.','qselect move moveassign transferdb printmove','Xarita tanlovi → pending move yoki Start → paused transfer → targetda Resume. Transfer avtomatik Resume qilmaydi.','sequence queue stage map session material schedule')
sts('routing',"""unselected Bir necha bosma nomzoddan bitta kelishilgan ID yo‘q, shu occurrence uchun Start ko‘rinmaydi.|qselect
pending Biriktirilgan yoki ruxsatli candidate. Queue yo‘q yoki pending. Requeued session emas.|qselect moveguard
reserved O‘z live rang sinovi bor.|moveguard pre
working Shu targetda in_progress yoki aktiv session.|moveguard transfer
suspended Paused yoki markerli pending va open run. Normal move uchun boshlangan ish.|transfer
held Tegishli hold yoki frozen target.|transfer local
finished Completed queue occurrence. Keyingi kirim alohida reentry.|transfer qexec""",kind='derived')
facet('routing','multi','pending working suspended finished','Operation Print emas, cooperative alternative nomzodlari mavjud','Tarixiy assignment ham boshqa nomzodlarni avtomatik yashirmaydi.','qselect stage','qalts stpeer')
guard('routing','Boshqa faol canonical ID, ikkala profile reroute ruxsatli, operation mos, print bo‘lmasa technology ham bir xil, target capability yetarli. Print width va station count, Flexo profili va flexo_lak istisnosi.','printcap move moveguard','MoveNotAllowed','moveprof movecolour move78')
guard('pending_move','Aynan source/orderda o‘z live holdi yo‘q. Queue bo‘lsa pending va open session yo‘q. Alternative guruh targetga mos. Ikkala stored sequence commitda teng.','move moveguard movedb','StartedOrderMoveRequiresTransfer / QueueReorderConflict / PrintPreflightActive','moveok movestale movelive movebatch movebad')
guard('tr_target','Sabab va key 1..200 baytli key bilan. Targetda shu order qatori yoki open run bo‘lmasin. Printing yagona mos occurrence, boshqa turda ayni Pause batch bitta, requeued bo‘lsa nolta ham mumkin. Witnesslar qulf ostida tekshiriladi.','moveguard transfer transguard transferdb printmove','ApparatusTransferTargetConflict / SessionMismatch / ProgressMismatch / IdempotencyConflict','qtransferno trdet trinput trretry trbad')
for a in ['move','move_batch']:
    action('routing',a,'unselected,pending>pending','move-batch' if a=='move_batch' else 'move','mgr','Pending. Boshqa orderdagi hold to‘siq emas. Bosma kontrakti va hisob maydonlari saqlanishi tekshiriladi.','routing pending_move','move moveassign moveguard movedb movhttp printcap','Mapdagi target yoki guruh assignment yangilanadi. Target tail, source dan olinadi.','map queue sequence',upd='Map va ikkala apparat tartibi bir transactionda',hist='Yangi transfer receipt yaratilmaydi.',side='Live, targetda yangi eligibility.',flow='move',other='D',deny='O‘z preflighti, pending bo‘lmagan queue yoki open run mavjud. Global yoki lokal holdning o‘zi uchun guard alohida tekshiriladi.',back='Yana pending move shartlari bilan qayta joylash.',replay='Batch stale bo‘lsa barchasi rollback.')
revise('routing.held.move',verdict='UNKNOWN',target=None,confidence='UNKNOWN',precondition='Faqat lokal hold bor-u, queue hali pending bo‘lsa mustaqil tekshiruv dalili yetishmaydi.',database='UNKNOWN')
revise('routing.held.move_batch',verdict='UNKNOWN',target=None,confidence='UNKNOWN',precondition='Faqat lokal hold bor-u, queue hali pending bo‘lsa mustaqil tekshiruv dalili yetishmaydi.',database='UNKNOWN')
action('routing','transfer','suspended>=','Apparatus transfer','mgr','Source ish paused yoki requeued. Global va source local hold yo‘q. Target boshqa order bilan band bo‘lishi mumkin.','transfer tr_target routing','movhttp transferdb transguard transfer printmove moveguard','Qolgan ish targetga. Printda oldingi producer node va output tarixi qoladi. Boshqa turda paused batch va parent.next_apparatus ham o‘zgarishi mumkin.','map sequence queue session wip material schedule',add='mini_apparatus_order_transfers, kerak bo‘lsa print target node va edges',upd='Map, ikkala sequence, queue, run, band inputlar, material assignment, paused schedule',delete='Source queue qatori',hist='Reason, actor, transfer_id va session.payload.last_apparatus_transfer',side='Target tail. Print setup/material talabi yangilanadi. Oldingi re-pause o‘chadi.',back='Avtomatik undo yo‘q. Yangi transfer shartlari bilan manbaga qaytish mumkin.',flow='transfer',other='D',deny='Mos paused yoki requeued source va session yo‘q yoki hold bor.',replay='Ayni key order, from va to bilan receipt qaytaradi. Keyingi transferni ortga olmaydi.')
def route_step(a,m,why,g,f):
    action('routing',a,m,why,'derived','Manba navbat yoki session amali va shu occurrence.',''+g,'qexec qselect predb local ctrrestore transfer','Joriy routing holati qayta olinadi.','queue session',upd='Asosiy buyruq queue yoki session va holdni o‘zgartiradi.',flow=f,other='-')
route_step('trial','pending>reserved','Print hold','pre_begin','preflight')
route_step('release','reserved>pending','Failed yoki cancel','pre_rev','preflight')
route_step('start','pending,reserved,finished>working','Start, finished dan faqat qayta kirim','queue_scope queue_input','queue')
route_step('stop','working>suspended','Pauza','queue_scope','queue temporary rp')
route_step('resume','suspended>working','Targetda davom','queue_scope capacity queue_first','queue resume_temp')
route_step('finish','working,suspended>finished','Finish yoki maxsus yopish','queue_control','queue decision reclose')
route_step('freeze','reserved,working,suspended,pending>held','Hold','ctrl_scope','queue control')
route_step('unfreeze','held>suspended:run held>pending:empty','Tegishli session bor yoki hali yo‘q','ctrl_release','control')
route_step('reopen','finished>suspended','Reactivation','re_select','reopen')
route_step('cancel_start','working>pending','Untouched Startni qaytarish, avval pending','cs_undo','cs return_scan')
addrefs('queue.*.transfer session.*.transfer','transferdb transguard printmove moveguard printcap')
for token in ('queue.*.transfer','session.*.transfer'):
    for row in findrows(token):row['guards']+=gs('tr_target routing')
cover('routing.pending.move',vsx='moveok movetail',ng='movelive movestale')
cover('routing.pending.move_batch',vx='moveok',ng='movebatch')
cover('routing.reserved.move routing.reserved.move_batch',n='movebatch')
cover('routing.working,suspended,finished.move',n='movebad')
cover('routing.suspended.transfer',vsxh='trdet trtemp trinput trpend qtransfer',d='trretry')
cover('routing.held,finished.transfer',n='qtransferno')
cover('routing.suspended.resume',vsx='trtemp trpend trdet',ng='trbusy')
cover('routing.working.stop',vsx='trtemp trdet')
cover('routing.pending.start',vs='trtemp')
cover('routing.pending.trial routing.reserved.release routing.reserved.start',vs='prerun')
pair('trtemp','routing.pending.start routing.working.stop routing.suspended.transfer routing.suspended.resume')
scenario('20','Start → Machine reassignment → Resume','session.empty.start routing.working.move session.active.resume','Start mumkin. Faol ishda normal move ham transfer ham rad. Shuning uchun oxirgi qadamga o‘tmaydi. Darhol Resume ham rad.','Ish source da active qoladi.','Alohida SEQ-TRANSFER da mos pauzadan keyin ko‘chirish.','moveguard move transfer qstat','','Aynan aktivda ikkala endpointni birga sinash kerak.',False,True,'movebad qmovebad trtemp')
scenario('transfer','Start → Temporary Pause → Transfer → Resume','session.empty.start session.active.temporary session.paused.transfer session.paused.resume_temp','Printda mos target, marker va resurslar. Ko‘chirish slot olmaydi. Target band bo‘lsa Resume rad.','Eski outputlar va ayni session ID. Target setup va material guardlari qayta hisoblanadi.','Yangi apparatda davom yoki kutish.','transfer printmove transferdb tp resume','trtemp','',False,True,'trbusy trinput')
link('routing','material','Transfer','Aynan source va orderga biriktirilgan barcode assignmentlar targetga yoziladi.','moveguard transferdb transguard','qtransfer')
link('routing','wip','Print transfer','Ishlatilayotgan kirimning apparati almashadi. Oldingi bosilgan outputlar tarixiy manbada.','printmove transferdb transfer','trinput trdet')
link('routing','schedule','Transfer','Faqat paused interval targetga boradi, planned avtomatik ko‘chmaydi.','capmove','')
inv('transfer','Bitta open joriy ish ko‘chganda source va targetda ikkita faol nusxa qolmasligi lozim.','routing session sequence wip schedule','routing.*.transfer session.*.transfer','Target conflict, order, uskuna va idempotency locks, SQL precondition va transaction.','O‘zgargan map, stale barcode yoki target band bo‘lsa Resume alohida qaror.','transferdb transguard printmove transfer','trinput trtemp trretry trbusy trpend','A → B → A va birinchi key retryni QR, paused rezerv va worker scope bilan tekshirish.')
rev('transfer','Ko‘chirish map, assignment, queue va session joyini yangilaydi.','Keyingi mos transfer bilan target almashishi mumkin.','Oldingi transfer receipt, ishlab chiqaruvchi identifikatori va print output tarixi o‘zgarmaydi.','Endi active yoki completed bo‘lsa oddiy transfer rad.','Eski key so‘roviga eski receipt, keyingi ko‘chish qoladi.','transfer transferdb printmove moveguard','trretry trdet')
