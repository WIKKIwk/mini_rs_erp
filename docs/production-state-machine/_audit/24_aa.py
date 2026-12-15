ref('astapi','h:astatka','production_map_bosma_astatka','production_map_laminatsiya_astatka','production_map_rezka_astatka','laminatsiya_astatka_shift_response',(263,279),(310,328))
ref('astb','c:astatka/bosma','record_bosma_astatka',(36,106))
ref('astlr','c:astatka/service','record_laminatsiya_astatka','record_rezka_astatka',(149,218),'rezka_astatka_snapshot','astatka_initial_from_at')
ref('astanchor','c:stage_execution','astatka_execution_anchor')
ref('astpg','p:stage_execution','stamp_report_tx','commit_report_tx',(153,221),'rezka_receipt','commit_rezka_report')
ref('astshift','c:astatka/lamination_shift','laminatsiya_astatka_snapshot','record_laminatsiya_astatka_shift',(158,206),(241,296),(320,351),(390,419))
ref('astadjust','c:prepared_queue_action','into_lamination_report_queue_write',(47,72))
ref('astspg','p:lamination_astatka','laminatsiya_astatka_commit_by_request_id','commit_laminatsiya_astatka',(190,234),(304,357))
ref('astddl','g:143',1)
ref('astrezddl','g:149',1)
ref('layerapi','h:layer_remainders','production_map_layer_remainders','production_map_layer_remainder_reprint','layer_remainder_principal','layer_remainder_scope','validate_layer_print','layer_remainder_print')
ref('layers','c:layer_remainder','LaminationSettings','prints_remainder','dispositions','layer_remainder_meter','layer_remainder_wip_basis','layer_remainder_opening_basis','validate_layer_remainder_apparatus','record_layer_remainder')
ref('layerspg','p:layer_remainder','eligible_session','removed_wip_source_owned','validate_removed_wip_source_tx','wip_source','mounted_raw_source_ids','raw_source','record_layer_remainder','source_already_returned')
ref('layersrc','p:layer_remainder_parts/session_sources_tx','session_sources_tx')
ref('layercommit','p:layer_remainder_parts/raw_event','raw_event','remainder_quantities','record_layer_remainder_tx',(90,119),(143,225),(282,342),(360,375))
ref('layerop','p:layer_remainder_opening_wip','source_tx','session_sources_tx','record_tx',(193,233))
ref('layerddlops','g:142',(5,25))
ref('layerddlops2','g:186',(7,20))
group('c:layer_remainder_tests',"""lrbind 42 Ikki kg field, to‘g‘ri original va nol.
lramb 68 Noaniq, missing va changed manba.
lrstale 101 Fizik ID eskirishi va tarix.
lrglue 155 Yelim rulon emas, eski passport almashtirmaydi.
lrop 174 Opening WIP o‘z field va switch.
lrswitch 213 Alohida switch.
lrmeter 232 Net ulushi va yaxlitlash.
lrinvalid 251 Noto‘g‘ri miqdorda stock yo‘q.""")
group('t:layer_remainder_wip',"""lrnocount 148 Qoldiq ikkinchi output emas, lamination ochiq.
lrpartial 211 Oxirgi kirimgacha partial.
lrlocked 320 Correction yopiq, QR ildizgacha.
lrscan 347 Yangi QR bilan rescan, asl manba olinmaydi.""",'memory')
tst('lrprint','t:layer_remainder_http',145,'Offline raw qayta print, asl producer va tare.','http')
tst('lrpg','t:lamination_layer_remainder',56,'Balance, retry, WIP va materialni qayta ishlatish, stale va freeze, additional intake.','postgres')
tst('lropg','t:lamination_opening_wip_remainder',25,'Opening passport, descendant QR, zero va complete→pending.','postgres')
group('h:astatka_label_tests',"""lastlabel 98 Policy va manba.
lastfail 145 Nol va printer xatolari commitni o‘zgartirmaydi.
lastoutput 165 Remainder yorlig‘i o‘chganida output yorlig‘i saqlanadi.
lastop 198 Asl passport va WIP switch.""",'http')
group('c:tests/service_flow_rezka_astatka',"""raststage 4 Active, paused, completed, occurrence bo‘yicha to‘liq yoki minimal.
rastkey 282 Retry bitta, yangi kalitlar yig‘iladi.
raststale 337 Eski form rad, Reopen ortidan committed receipt saqlanadi.""")
tst('astcold','c:tests/service_flow',4117,'Cold glue hisobot anchori.')
pgtests('bosma_astatka','bast 6 PG bosma yozuvi qo‘shimcha output yaratmaydi.')
httptests('queue_progress/bosma_astatka','bastapi 16 Bosma report running, paused va completed o‘zgarmaydi.')
tst('rastpg','t:rezka_astatka_idempotency',55,'PG atomic retry va restart.','postgres')
role('ast','Aparatchi, rezka master yoki ruxsatli boshqaruvchi','AdminAccess | ProductionMapManage | ApparatusQueueManage','Actor auditda. Oddiy hisobotda oldingi session egasi bilan tenglik yo‘q.','Admin workspace yoki assigned ID.','Layer disposition bo‘lsa fizik manbalar.','astapi astb astlr astshift')
role('layer','Laminatsiya qoldig‘i kirituvchisi','AdminAccess | ProductionMapManage | ApparatusQueueManage. GET ProductionMapRead ham.','Recorded_by_ref retry kalitida. Standalone session workerga tenglik sharti topilmadi.','Admin workspace yoki ProductionMapRead bo‘lmasa assigned. Laminate va uses_lamination_workflow.','Session input va revision.','layerapi layers layerspg')
guard('ast','Ayni order va apparatusda eng yangi (started_at_unix, session_id) anchori PGda aynan mos. Global frozen emas. Avvalgi to yoki initial start ≤ now. Total waste finite ≥0. Berilgan outputlar >0.','astanchor astpg astb astlr','Eskirgan anchor yoki order/metric xatosi.','bastapi qast qrast raststage')
guard('astb','Pechat, paint order va station mos. Effective frozen emas. Completed anchor yoki queue in_progress, paused, completed. Oldin boshlangan run bor.','astb astapi','OrderNotStarted / ProgressInputInvalid.','bast bastapi')
guard('astr','Rezka, actor, session_id va 8–128 request. Stage berilsa exact occurrence. Isbotlangan intermediate da berilmagan uch toifa 0. Final yoki legacy unresolvedda uchalasi ≥0 bo‘lishi shart.','astlr astpg astapi','Stale session yoki boshqa payload rad.','rastkey raststage raststale rastpg qrast')
guard('astl','Lamination workflow. Ikkala leftover va chiqindi finite ≥0. Lak uchun film faqat 0 yoki omitted. Layer payloadsiz action faqat Pause yoki yo‘q.','astlr astapi','MetricsRequired yoki Invalid.','qast astcold')
guard('astshift','Laminate, actor va latest session ID, request 8–128, active control. Explicit unique layers yoki weights. Hamma source va revision mos. Majburiy materialda bo‘sh source rad. Lakda raw/film yo‘q. Active yoki Complete uchun worker_ref mos.','astshift astspg layers','QueueActionNotAllowed yoki revision conflict, hech bir layer qisman saqlanmaydi.','lropg lrpg lramb lrstale lrbind lrglue')
guard('astfinish','Complete, full report talabi, hali tugamagan run. Brutto − bobina va metr musbat. Explicit ro‘yxat bo‘lsa tegishli positive qatlamlar soni leftoversga teng. Oddiy queue preconditions ham.','astshift astadjust astspg','QueueActionNotAllowed / invalid.','lropg')
guard('layer','Fizik source_kind va ID, shu scope va session, revision >0, oldin qaytarilmagan. Global frozen/freeze_requested yo‘q. Qoldiq netdan oshmaydi. Musbatda metraj va net musbat. 0 faqat shift disposition.','layers layerspg layersrc layercommit layerop layerddlops layerddlops2','Conflict, StockUnavailable yoki Invalid.','lrmeter lrinvalid lrpg lropg lrstale')
guard('layer_single','Standalone POST da remaining>0, request ID 8–128 va session active emas. Raw faqat completed. WIP mos sessionga tegishli, waiting faqat removed input guvohi va boshqa faol claim yo‘q.','layers layerspg layercommit layerop','QueueActionNotAllowed / Conflict.','lrpg')
guard('layer_retry','Actor ref va ayni request JSON. Yangi requestda ayni source qayta ishlatilmaydi.','layerspg layercommit layerddlops astspg','Boshqa payload rad.','lrpg')
guard('layer_label','Ayni apparat, order va operation. Chop soni ko‘pi bilan 1. Musbat QR. Avtomatik printda raw va WIP switchlar alohida.','layerapi layers astapi','Disabled yoki print natijasida xato, saqlangan operatsiya qoladi.','lrprint lastlabel lastfail lastop lastoutput lrswitch')
