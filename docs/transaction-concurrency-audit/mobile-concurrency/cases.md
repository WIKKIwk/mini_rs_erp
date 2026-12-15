# Mobil holatlar

[Matritsa](scenarios.csv) · [Tekshiruv tartibi](README.md)

## MOB-CAP-READ-001 · Sig‘im sahifasida eski snapshot yangisini bosishi

STATICALLY_PROVEN · OP-CAPACITY-001,OP-DOWNTIME-001

Bitta mounted panel, to‘g‘ri tanlangan apparat va sabab. Ikki alohida vaqt qatori. Eski ro‘yxat [A], yangisi [A,B]

**To‘xtatish nuqtasi.** Birinchi _load uchun capacity A javobini ushlab, mapsni tugat. Ikkinchi Future.waitni oldin tugat

T1 A POSTdan oldin B ham yuboriladi → T2 A commit va javob, _load R1 eski holatni o‘qiydi → T3 B commit va javob, _load R2 yangi holatni oladi → T4 R2 Future.wait tugaydi, _snapshot va formaga yangi qiymatlar yoziladi → T5 R1 oxirida tugaydi, mounted hali true, eski qiymatlar formaga yoziladi

**Kutish.** R2dan keyin R1 UIga tegmaydi. DB ikkala yozuvni saqlaydi

**Kod yo‘li.** _load da generation va revision tekshiruvi yo‘q, eski ro‘yxat va controllerlar qayta o‘rnatiladi. Bu joyning o‘zi DBni qayta yozmaydi

`V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel.dart:259-291` · `V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:6-44,310-347` · `V:lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:5-32,104-146`

## MOB-CAP-TAP-001 · Bekor turish tugmasi javobdan avval qayta yuboradi

STATICALLY_PROVEN · OP-DOWNTIME-001

Bir marta to‘ldirilgan davomiylik va sabab, IconButton yoqilgan

**To‘xtatish nuqtasi.** Birinchi POST future ochiq tursin, tugmani ikkinchi marta bosing

T1 Tap A tekshiruvdan o‘tadi va bo‘sh IDli POSTni kutadi → T2 Tap B _saving tekshiruvisiz ayni qiymat bilan POST qiladi → T3 Ikkalasining javobini alohida bo‘shat va POST sonini tekshir

**Kutish.** Bitta niyat bir marta yuborilsin, xatoda status ko‘rinsin

**Kod yo‘li.** Ikki POSTga yo‘l bor. Bir soniya va boshqa soniyadagi bazaviy natija RACE-DOWNTIMEda alohida

`V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel.dart:282-291` · `V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:162-190,310-347` · `V:lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:104-145`

## MOB-CAP-DISPOSE-001 · Yopilgan sig‘im paneliga kelgan kech javob

POTENTIAL_RISK · OP-DOWNTIME-001

Downtime POST pending, controller yaratilgan

**To‘xtatish nuqtasi.** POST ACK oldidan panelni tree dan olib tashla

T1 dispose _downtimeReasonni bo‘shatadi → T2 Server success qaytadi → T3 _addDowntime mountedni tekshirmay clear va keyin loadga o‘tishga urinadi

**Kutish.** Dispose qilingan controller ishlatilmasin, ortiqcha o‘qish bo‘lmasin

**Kod yo‘li.** Disposed controllerga clear urinish yo‘li bor. Debug assert yoki release ta’siri widgetda tekshirilmagan

`V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel.dart:75-92` · `V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:322-347`

## MOB-QUEUE-READ-001 · Yangilangan ishchi navbatiga eski GET kelishi

PROTECTED · OP-START-001,OP-PAUSE-001,OP-FINISH-001,OP-RESUME-001

Worker mounted, canonical epoch E, oldingi rev 4. R1 rev 5 bilan kutadi

**To‘xtatish nuqtasi.** Live yangilanish rev 6 qo‘llanganidan keyin REST R1 completerni tugat

T1 R1 oldingi generationni oladi → T2 R2 live E6 qo‘llanadi va generation oshadi → T3 R1 E5 keladi. scope, generation yoki decision uni ushlaydi

**Kutish.** UI E6da qoladi, E5dan action ochilmaydi

**Kod yo‘li.** Tekshirilgan canonical tarmoqda eski generation yoki kichik revision ishlatilmaydi. Yangi noma’lum epoch va legacy alohida

`V:lib/src/features/production/presentation/orders/sync/live_state.dart:512-560,899-954` · `V:lib/src/features/production/logic/order_sync.dart:81-103` · `V:lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart:19-39`

## MOB-QUEUE-DUAL-001 · Bir UI va ikkita ekran bitta Finishni yuborishi

PROTECTED · OP-START-001,OP-FINISH-001,OP-PAUSE-001

Ayni apparatus va order, bitta State, ikkita callback

**To‘xtatish nuqtasi.** API javobini kechiktirib bir State ichida ikkinchi actionni chaqir

T1 Birinchi _beginQueueAction keyni qo‘shadi → T2 Ikkinchi add false bo‘ladi, handler null qaytaradi → T3 finally keyni olib tashlaydi

**Kutish.** Bitta mounted list egasida bitta HTTP

**Kod yo‘li.** Bitta ro‘yxat ichida to‘siq bor. Ikki mustaqil State yoki telefon o‘z setiga ega, server himoyasi alohida

`V:lib/src/features/production/presentation/orders/production_orders_state.dart:1092-1145` · `V:lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1734-1791,2023-2028`

## MOB-AUTH-RETRY-001 · 401 qayta urinishida dastlabki niyat boshqa actor bilan ketishi

POTENTIAL_RISK · OP-START-001,OP-FINISH-001,OP-DOWNTIME-001

Ikkita sun’iy profil, markerlari A va B, bir xil obyektga huquq. Ilova switch yo‘li ochiq. A mutationni yuboradi

**To‘xtatish nuqtasi.** Mock birinchi so‘rovga javob berishdan avval Bni active qil, so‘ng A uchun 401 ber

T1 A client send natijasini kutadi → T2 B active, eski so‘rov 401 → T3 _reauthenticateFromStorage amaldagi Bni oladi → T4 _sendAuthorized sendni yana chaqiradi. Queue va downtime closure ichida joriy URL va token olinadi → T5 B sifatidagi jo‘natish ehtimolini mockda tekshir

**Kutish.** Actor o‘zgarganda eski niyat qayta jo‘natilmasin. O‘sha actorning token yangilanishi ishlasin

**Kod yo‘li.** Umumiy wrapperda asl scope tengligi yo‘q. UI applyni to‘sishi serverga jo‘natishni orqaga qaytarmaydi. Real switch navigatsiyasi va ERP ruxsati shartli

`V:lib/src/core/api/mobile_api.dart:487-494,505-518,541-591` · `V:lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart:74-86` · `V:lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:124-132` · `V:lib/src/core/session/accounts/account_switch_controller.dart:82-86` · `V:lib/src/core/session/session_read_scope.dart:6-20` · `V:lib/src/core/api/preparation/mobile_api_preparation.dart:317-327`

## MOB-LAM-SCOPE-001 · Laminatsiya pending kaliti turli serverlarda bir xil

POTENTIAL_RISK · OP-LAM-SHIFT-001

Ikki soxta origin, bir xil ref, stansiya, order, bir xil completeStage. A local command saqladi

**To‘xtatish nuqtasi.** A javobidan oldin app restart, B originni yukla va o‘sha orderni och

T1 B local kalitni yaratadi, u originga bog‘liq emas → T2 A drafti olinadi, uning request_id bilan Bga GET ketishi mumkin → T3 Receipt yo‘q, qayta urinish oynasi chiqadi. B hamon joriy scope bo‘lsa tasdiqdan keyin POST ehtimoli bor

**Kutish.** Bir origin yoki roldagi pending boshqasida ko‘rinmasin

**Kod yo‘li.** Storage key to‘qnashadi. Xuddi shu sessiya va ruxsat bo‘lmasa backend yozmasligi mumkin. Cross-server saqlash isbotlanmagan

`V:lib/src/features/production/presentation/orders/worker/layer_remainders.dart:14-55,71-83,126-136,159-187` · `V:lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:2924-2943`

## MOB-BOSMA-RESTART-001 · Bosma pending ID process bilan yo‘qolishi

POTENTIAL_RISK · OP-BOSMA-001

Ayni yaroqli hisobot, rasm yo‘q. Server commit qiladi. A ilova natijani olmaydi

**To‘xtatish nuqtasi.** Mock transport javob o‘rniga timeout beradi. Test instance xotirasini qaytadan yarat

T1 A Mapga key joylaydi → T2 A commitdan keyin ikki variant. Birinchi variant shu processda yana ayni formani yuboradi, ikkinchisi boshqa processda takrorlaydi → T3 Yangi map putIfAbsent bilan yangi ID ajratadi

**Kutish.** Bitta niyat, bitta report. Noaniq avvalgi natija qayta olinmaguncha yangi report ochilmasin

**Kod yo‘li.** Bir process va saqlangan keyda replay mumkin. Restart yoki 64 tadan oshib eski key chiqsa yangi request. Server o‘sha paytda yana ruxsat bersa yangi report bo‘lishi mumkin

`V:lib/src/core/api/admin/mobile_api_admin_bosma_astatka.dart:4,76-111` · `E:src/core/production_map/astatka/bosma.rs:56-108` · `E:src/http/handlers/admin/production_maps/astatka.rs:49-104`

## MOB-RPS-PRINT-001 · Printer bajargan nusxa va tasdiqlangan nusxa soni farqlanadi

STATICALLY_PROVEN · OP-BATCH-CONFIRM-001

Local transport, ikki yorliq, printer mock ikkala ishga OK. Birinchi confirm OK

**To‘xtatish nuqtasi.** Ikkinchi confirmni server qabul qilgach javobni yo‘qot

T1 E1 print, confirm, completed 1 → T2 E2 print OK, confirm timeout → T3 catch completed=1 bilan 1/2 ta mahsulot chop etildi xabarini quradi, refreshni navbatga qo‘yadi

**Kutish.** Chop va saqlash bo‘yicha alohida holat, E2 noaniq. Qayta bosishdan avval E2ni topish

**Kod yo‘li.** Bu loopda ikkita print OK, xatoda 1/2 chop etilgani aytiladi. Ikkinchi EPCni shu holatda diskka saqlash ko‘rinmadi. Real fizik qog‘oz sinovi yo‘q

`V:lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart:45-96,197-223` · `E:crates/mini_rs_gscale_domain/src/service/recording.rs:35-116`

## MOB-RPS-GET-001 · Eslatilgan tara o‘zgarishidan keyin eski GET

PROTECTED · OP-TARE-001,OP-BATCH-CONFIRM-001

Ayni operator paneli eski revision bilan, batch ochiq, GET A boshlangan

**To‘xtatish nuqtasi.** A returnini ushlab, B update ACK bilan _applyRsBatchSessionni tugat

T1 A oldingi generationni oladi → T2 B yangi revni qo‘llab generationni oshiradi → T3 A qaytsa generation teng emas, applyga kirmaydi

**Kutish.** B rev o‘zgarishsiz qoladi

**Kod yo‘li.** Tekshirilgan GET javobi keyin qo‘llanmaydi. Mustaqil yozuv javoblariga bu isbotni ko‘chirmang

`V:lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart:545-582` · `V:lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_02.dart:185-210,302-314`

## MOB-IROH-001 · Transport almashuvida tasdiqsiz POSTni yana uzatmaslik

PROTECTED · OP-START-001,OP-FINISH-001

Fake route ready, POST ≤1 MiB. Birinchi transport serverga uzatgan deb belgilansin

**To‘xtatish nuqtasi.** Native await uchun not-sent va oddiy timeoutni alohida yakunla

T1 Native timeout unknown ber → T2 Dart non-read va iroh_not_sent emasligida rethrow qiladi → T3 Alohida fixtureda iroh_not_sent bo‘lsa HTTPga o‘tadi → T4 HTTP xatoda POST uchun native switch yo‘q

**Kutish.** Unknown write uchun bitta yuborish. Aniq yetmaganiga fallback

**Kod yo‘li.** Dart route ichida tasdiqsiz yozuvga ikkinchi transport yo‘q. Native error kodining platformadagi aniqligi alohida

`V:lib/src/core/network/resilient_iroh_route.dart:254-308` · `V:lib/src/core/api/mobile_api.dart:393-415`

## MOB-SEQ-OPT-001 · Optimistik navbat o‘zgarishi timeoutdan keyin

PROTECTED · OP-SEQ-MOVE-001

Bitta apparat, A va B pending niyatlar, birinchi key K. Fake timer va ikkita snapshot

**To‘xtatish nuqtasi.** A response o‘rniga timeout, 1s fake clockni oldinga sur

T1 A optimistic apply, K bilan send → T2 A serverda saqlangan deb response uziladi → T3 Timerda o‘sha buyruq va K yana keladi → T4 Receiptga mos ACKdan so‘ng pendingdan tushadi → T5 B yangilangan version bilan davom etadi

**Kutish.** Niyat bir marta saqlanadi. Qat’iy rad bo‘lsa optimistic holat qayta olinadi

**Kod yo‘li.** Transientda saqlangan body, maxsus konfliktda yangi version va key, boshqa xatoda bekor qilish yo‘li. Restartga persistence isbotlanmagan

`V:lib/src/features/production/presentation/orders/transfer/move_state.dart:257-326,341-347,373-480` · `V:lib/src/features/production/presentation/orders/production_orders_state.dart:307-328` · `V:lib/src/core/api/admin/mobile_api_admin_sequence_move.dart:76-117`

## MOB-SPLIT-LOCAL-001 · Saqlangan bo‘lish buyrug‘ini qayta olish

PROTECTED · OP-SPLIT-001

Sog‘lom soxta prefs, bitta roll, bir xil actor. A payload P ID K

**To‘xtatish nuqtasi.** Transport A birinchi chaqiruvdan so‘ng timeout bersin. Ekranni boshqa State bilan och

T1 P oldindan prefsga yoziladi → T2 A noaniq, reload pendingni ko‘radi → T3 B avval o‘zgargan P2 so‘raydi, bloklanishi kerak → T4 B Pni aynan qayta uzatadi. Mos natija va keyin print

**Kutish.** Same key, bitta business effect va bolalar to‘plami

**Kod yo‘li.** Prefs ishlasa lokal o‘zgartirish cheklanadi. Printer qayta chiqishi mumkin, local disk kafolati emas

`V:lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:128-178` · `V:lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart:279-319`

## MOB-SWITCH-BODY-001 · Tasdiqlanmagan transferda foydalanuvchi o‘zgartirgan sabab

BUSINESS_DECISION_REQUIRED · OP-SWITCH-001

Bitta scope va O uchun Xdan Yga sabab A saqlangan, ACK yo‘q. Shu yo‘nalishda sabab B tanlandi

**To‘xtatish nuqtasi.** Fake prefsda A bo‘lsin, B send oldin retain natijasini yozib ol

T1 A buyruq saqlanadi, transport noaniq tugaydi → T2 B shu scope, order, from, to bilan yangi key va sabab yasaydi → T3 retain avvalgi commandni tanlaydi. HTTP A sabab va key bilan ketadi

**Kutish.** UNKNOWN. Avvalgi noaniq buyruqni aynan takrorlash to‘g‘ri bo‘lishi mumkin. Boshqa sabab niyatini ko‘rsatish tartibini tanlash kerak

**Kod yo‘li.** B sabab A ustiga yozilmaydi. Operator Bni saqladim deb o‘ylashi mumkin

`V:lib/src/core/api/admin/apparatus_transfer_command_store.dart:7-46` · `V:lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:290-334` · `V:lib/src/features/production/presentation/orders/transfer/move_state.dart:686-709`

## MOB-FINISH-NOTICE-001 · Noaniq server tasdig‘iga muvaffaqiyat rangi

BUSINESS_DECISION_REQUIRED · OP-FINISH-001,OP-MERGE-001

Ordinary Complete timeout, foydalanuvchi shu sheetda

**To‘xtatish nuqtasi.** POST awaitni TimeoutException bilan tugat, readback keyin javob bersin

T1 Javob yetmaydi → T2 Sheet eski controlni bo‘shatadi, readni so‘raydi → T3 Matn holatni tekshirishni aytadi, TopNoticeTone.success qo‘yiladi

**Kutish.** UNKNOWN. Tasdiqsiz amal qanday rang va belgi bilan ko‘rsatilishi kerak

**Kod yo‘li.** Matn noaniqlikni tushuntiradi, rang yakunlangandek talqin qilinishi mumkin. Foydalanuvchi xatosi isbotlanmagan

`V:lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1936-1971,1994-2021` · `V:lib/src/core/localization/app_localizations__productionTranslations_resplit_collection_07.dart:108-114`

## MOB-PREP-ACK-001 · Tayyorlovda shaklan JSON bo‘lgan bo‘sh muvaffaqiyat

POTENTIAL_RISK · OP-CONSUME-001,OP-RECEIPT-001,OP-REVERSE-001,OP-SCALE-001

Fake HTTP 200 bilan bo‘sh JSON obyekt yoki noto‘g‘ri kind. Haqiqiy ERP odatda to‘liq natija qaytaradi

**To‘xtatish nuqtasi.** POSTdan so‘ng response decode oldida bo‘sh Mapni ber, prefs remove va snackbarni kuzat

T1 A command prefsga yoziladi → T2 _preparationResponse 200 va Mapni qabul qiladi → T3 Validated callback yo‘q bo‘lsa pending o‘chadi → T4 UI request mazmunini solishtirmay muvaffaqiyat ko‘rsatishi mumkin

**Kutish.** Natija ID, tur va nishon yetishmaganda tasdiqsiz kalit saqlansin

**Kod yo‘li.** Koddagi Map tekshiruvi bo‘sh obyektni ham o‘tkazadi. Bunday javobni ERP amalda chiqargani isbotlanmadi. Noto‘g‘ri JSONda esa key saqlanadi

`V:lib/src/core/api/preparation/mobile_api_preparation.dart:224-235,252-277,337-354,962-974` · `V:lib/src/features/preparation/presentation/preparation_screen.dart:189-206` · `V:lib/src/features/preparation/presentation/preparation_order_consumption.dart:183-193` · `E:src/http/handlers/preparation.rs:366-378,397-454` · `E:src/db/postgres_preparation_parts/consume.rs:128-145` · `E:src/db/postgres_preparation_parts/create_material.rs:123-138`

## MOB-APP-RESUME-001 · Worker sahifasi yashirin paytda commit bo‘lishi

PROTECTED · OP-START-001,OP-FINISH-001,OP-CANCEL-001

Worker order ro‘yxati faol, A mutation, live stream va snapshotni to‘xtatish mumkin

**To‘xtatish nuqtasi.** Lifecycle paused ber, streamdan D1ni tut, A transport xatosi, resumed, so‘ng eski D1ni chiqar

T1 Pause recovery timer va oldingi live o‘quvchini to‘xtatadi → T2 A natijasi noaniq bo‘lsa reconcile kerakligi belgilanadi → T3 Resume live yo‘lini tiklaydi → T4 Oldingi generation live eventi yangi ekran holatini almashtirmasligi kerak

**Kutish.** Eski subscription natijasi qo‘llanmasin, status qayta o‘qilsin

**Kod yo‘li.** Generation va foreground eski live eventni cheklaydi. Tarmoq albatta tiklanishi yoki outbox orqali yozish kafolati yo‘q

`V:lib/src/features/production/presentation/orders/production_orders_state.dart:307-385,1131-1145` · `V:lib/src/features/production/presentation/orders/sync/live_state.dart:85-99,115-165,899-927`

## MOB-SCAN-BUSY-001 · Bitta skaner ikki bir xil QR beradi

PROTECTED · OP-START-001,OP-MERGE-001,OP-WORKER-USE-001

Bir sheetda ikkita bir xil yaroqli scan. Qo‘shimcha sinovda worker material paneli

**To‘xtatish nuqtasi.** Birinchi lookup yoki confirmni ushla, ayni qiymatni yana ber

T1 Quick scan active va oldin ko‘rilgan kalitni tekshiradi → T2 Ikkinchi qiymat faol scan vaqtida o‘tmaydi → T3 Material panelida _busy va _confirming o‘xshash vazifa bajaradi

**Kutish.** Bir UI ichida bitta qaror va bitta tegishli yozuv

**Kod yo‘li.** Bir State ichidagi overlap cheklanadi. Set tozalangach yoki boshqa telefonda true bo‘lishi mumkin

`V:lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:2145-2160,2467-2481` · `V:lib/src/features/material_link/presentation/worker_material_use_panel.dart:159-218`
