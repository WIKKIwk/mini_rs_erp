def group(s,items,kind='domain'):
    for line in items.strip().splitlines():
        key,num,claim=line.strip().split(' ',2)
        tst(key,s,int(num) if num.isdigit() else num,claim,kind)
group('c:queue_state/tests',"""qa 224 Navbat Start → Pause → Resume → Complete, har bosqich state.
qa2 208 Navbat boshida bo‘lmagan Start rad, keyin completed birinchidan keyingisi start oladi.
qmerge 243 Pending Merge rad. Ishda Merge state saqlaydi.
qfreeze 255 Frozen Resume rad, navbat o‘zgarmaydi.
qfirst 104 Strict ketma-ketlik o‘zgarishi va band apparatda Start/Resume rad.
qbusy 144 FreePick band apparatda Resume state ni o‘zgartirmaydi.
qstartbusy 289 Ikkinchi Start boshqa order bandligida rad.
qpre 75 PrintPreflight wire qiymati va aktiv slot.""")
group('t:temporary_pause',"""tmpurgent 206 B ishga tushadi, A Resume bandlikda rad. A ning vaqt, session va QR saqlanishi, replay.
tmpseq 307 Strict bir nechta paused uchun amaldagi birinchini tanlaydi.
tmpmove 375 Ko‘chirilgan paused ish Resume qiladi, avval tayyorlangan move eskiradi.
tmppre 432 Birinchi order rang sinovidan keyin start oladi.
tmpfree 487 FreePick uzoqdagi shoshilinch orderni boshlaydi.
tmpguard 520 Xato assignment, eski token, frozen rad. Assigned hamkasb to‘xtatganda egasi saqlanadi.
tmpcycle 640 Ikki temporary sikli, yangi token, bitta physical clock, oddiy pause output talab qiladi va vaqt yangilanadi.
tmprezka 702 Kesishda yozilgan kadr, QR, kirim, lineage, cycle va vaqt ikki amalda saqlanadi.
tmpclock 796 Eski checkpoint olib tashlanishidan oldin fizik soatni to‘ldiradi.""",'memory')
group('t:temporary_pause/capacity',"""tmpcap 84 Joyi qayta berilgan paused intervalni Resume qilmaydi.
tmpdown 132 Faol downtime control va buyruqni to‘sadi.
tmpint 64 Barcha interval birga to‘xtaydi.
tmpdet 186 Detached ishchi sessiyasi boshqa order ishlayotganda saqlanadi.
tmpcancel 44 Eski cancelled rezerv keyingi Startga to‘sqinlik qilmaydi.""",'memory')
group('t:temporary_pause_postgres',"""pgtemp 279 Bir xil token bir receipt, reload va Resume dan keyin eski so‘rov joriy ishni qaytarmaydi.
pgstale 566 Eski token hamda tayyorlangan eskirgan Resume rad.
pgtempraw 763 Uskunada saqlangan stock va yangi reservation tekshiruvi.
pght 641 HTTP assignment va yuborilgan o‘lchovlar rad.""",'postgres')
group('t:temporary_pause_postgres/capacity',"""pgcap 65 Parallel claimlardan faqat bitta queue va session.
pgcapmap 365 Tayyorlanishdan keyingi map revision almashuvi rad, qayta o‘qib davom etadi.
pgreserve 324 Rezerv replay va cancellation run ga tegmaydi.
pgblock 222 Yangi egallangan intervalga Resume taqiqlangan.""",'postgres')
group('t:resume_re_pause',"""rptime 209 WIP production time va history saqlanadi.
rprepeat 325 Oldingi resume_id retry yozuvni ortga olmaydi, yangi ID bilan sikl takrorlanadi. Fixture active dan boshlanadi.
rpowner 389 A → boshqa A. Oldingi owner rad, yangi ijrochi qoladi, eski batch egasi o‘zgarmaydi.
rprm 453 Aparatchi → rezka master. Boshqa rol yoki begona ref rad. RollDetached tiklanadi.
rpnegative 584 Ish, xomashyo, report, admin mutatsiyasi yoki egasi almashgach rad.
rprace 653 Parallel output va re-pause dan faqat bittasi ta’sir qiladi.
rpapi 686 HTTP worker ruxsati va soxta metrikalar rad.""",'postgres')
group('t:cancel_start',"""csok 226 Aparatchi uchun Startni bekor qilish, QR, vazn va lokatsiya, begona ijrochi, yangi Start va eski token.
csbad 304 Keyingi ish, eskirgan resurs va checkpoint yo‘qligida rad. O‘zgarish yo‘q.""",'postgres')
group('t:cancel_start/resources',"""csraw 99 Stock status, qty, reservation va payload qaytadi. usage_cancelled delta 0. Keyingi o‘zgarish rad.
csopening 186 Opening QR, miqdor va intake identifikatori saqlanadi.""",'postgres')
group('t:cancel_start/scanned_wip',"""scanopening 5 Opening batch waiting va original QR bilan qaytadi.
scanlegacy 54 Noaniq eski sarfda merge manbasini qaytarmaydi.
cslabels 96 Rezka yorliq sozlamalari ikkala qaytarish yo‘lida saqlanadi.
scanmerge 184 Merge dan so‘ng avval birinchi, so‘ng oxirgi input qaytariladi. Retry qayta ta’sir qilmaydi.
scanout 268 Outputdan keyin eski token rad va WIP o‘zgarmaydi.
scanlater 316 Oldingi input chiqim berganda ham yangi ishlatilmagan kirimni chiqarish mumkin.
scanother 362 Begona worker, noto‘g‘ri stage, o‘zgartirilgan kirim rad.""",'postgres')
group('t:work_reactivation',"""rerm 323 Rezka master mos kesishni qayta ochadi va ish boshlamasdan yopadi.
reok 390 Yangi paused session, manba completed, output miqdori, rezerv va retry.
rebad 531 Eski token, begona apparat, busy va yakuniy closure bloklanadi.
reraw 603 Sarf kompensatsiyasi, bir xil stock nusxalanmaydi.
reextra 692 Faqat yangi output, keyingi Complete dan keyin qayta ochish mumkin.
reop 768 Opening intake status va marshrut tekshiriladi.
reframe 853 Kadr yozilishi va avvalgi rezervni bir marta bo‘shatish.
reapi 930 Keyingi Complete dan so‘ng oldingi HTTP tokenni tasdiqlaydi.""",'postgres')
group('t:work_reactivation/continuation',"""relam 207 Laminatsiya input uchun reopened, oldingi chiqim downstream egasida qoladi.
repeer 273 Preview dan keyingi downstream claim davomga xalaqit qilmaydi.
reother 321 Boshqa ijrochi ochishi mumkin. Token faqat requesterga tegishli.
reowned 423 Begona input yoki almashtirilgan output rad.
rerem 460 Qaytarilgan remainder uchun QR, parent qayta tiklanmaydi.
rezero 621 Nol qoldiqda yangi input kerak, eskisi qayta olinmaydi.
refilm 739 Film nol bo‘lganda consumed stock reactivated yoki reclose holatda qaytmaydi.""",'postgres')
group('t:work_reactivation/reclose',"""rcpend 5 Tugamagan bosqichdagi yopish yangi Startga yo‘l qoldiradi.
rcreport 76 Astatka report saqlanadi, yangi output rad.
rcok 115 Parallel Reclose, yangi davrada boshqa token. Eski hisobotlar saqlanadi.
rcbad 216 Owner yoki stage xato, Resume va Re-pause dan keyin Reclose rad.
rcrem 273 Jismoniy qoldiqni reclose yo‘qotmaydi.
rcrace 415 Ikki xizmatda Resume va Reclose birga o‘tmaydi.""",'postgres')
group('c:tests/service_flow',"""qtransfer 867 Mos pechatlar orasida paused ish atomar ko‘chadi.
qtransferno 1059 Frozen yoki completed bosqichga transfer rad.
qmovebad 1264 Boshlangan order oddiy move bilan ko‘chmaydi.
qmaterial 1620 Ish boshlash uchun staged scan.
qoptional 1839 Optional lekin biriktirilgan material ham skan talab qiladi.
qextra 1953 Qo‘shimcha xomashyo faqat biriktirilgan worker, active order.
qassign 2185 Mos apparatlar tanlovi va assignment.
qgroups 2346 Turli requirement guruhlariga alohida scan.
qfinal 2631 Final pause chiqimi ishlash davom etsa ham tayyor mahsulot.
qdetach 2771 RollDetached session va batch, QR bilan Resume, order in_progress.
qclose 3028 Yangi batchsiz yopish, begona assignment va ikkinchi yopish rad, qo‘shni ish saqlanadi.
qaba 3063 Oldingi closing batch, Resume dan keyin tayyorlangan eski commit va qo‘shimcha output rad.
qflow 3095 Pause va Finish outputlari keyingi laminatsiya uchun waiting qoladi.
qhand 3209 Laminatsiya handoff, yechish va davom.
qcold 3214 Sovuq yelimda handoff, yechish va davom.
qqr 3405 Oldingi QR yo‘q Start rad.
qsource 3631 Downstream pauzada asl kirim in_use, Complete da processed, chiqim waiting.
qrez 3766 Rezka input va output kadrlarini Resume saqlaydi.
qnoresume 4050 Mos WIP bo‘lmasa Resume rad va navbat paused.
qast 4112 Laminatsiya qoldig‘i old hisobotdan hisoblanadi.
qrast 4198 Rezka shkalasi va nollar.
qclaim 4499 Downstream started → input in_use.
qalts 4736 Faqat tanlangan QR band, peer ko‘rinadi.
qchild 4899 Parent processed, yangi chiqimda lineage.
qmore 4969 Boshqa kirim qolganda pending va partially_completed, ikkinchi kirim ishlovdan o‘tadi.
qwrong 5204 Mismatched QR va batch rad.
qonly 5289 Faqat ID berish yetarli emas.
qgoods 5496 RollComplete final batchni tayyor mahsulotga qabul qilish.
qgoods2 5581 Pause final batchni tayyor mahsulotga qabul qilish.
qfix 5807 Owned waiting tuzatish va revision.
qfixbad 5897 Begona yoki in_use tuzatish rad.
qrepeat 6416 Bir xil uskuna takrorlangan stage lar alohida.""",'memory')
group('c:tests/resume_work_session',"""qmulti 200 Pechatda bir necha Detach va Resume, double Resume rad, oxirida Complete.
qused 205 Laminatsiya ishlatayotgan outputni olmasdan pechat davom etadi.
qdone 210 Keyingi bosqichda processed bo‘lgan outputdan keyin pechatni davom ettirish.
qlamrs 232 Rezka outputni band qilganda laminatsiya inputini saqlaydi.
qlamno 307 Missing, o‘zga yoki finished inputda rad.
qoprs 371 Opening input va chiqim saqlanadi.""",'memory')
group('c:tests/printing_transfer',"""trdet 57 Detached dan paused ga printing transfer, tarix va yangi output.
trtemp 141 Vaqtinchalik pauzani yangi uskunada qo‘shimcha outputsiz davom ettiradi.
trretry 203 Ikkinchi transferdan so‘ng birinchi javobni takrorlaydi.
trinput 368 Faqat o‘rnatilgan input ownership ko‘chadi.
trbusy 590 Target band bo‘lsa paused ko‘chadi, Resume rad.""",'memory')
group('c:tests/requeued_transfer',"""trpend 31 Requeued pending va session saqlanadi, yangi mashinada Resume.
trbad 238 Marker yo‘q pending rad.""",'memory')
group('c:tests/order_control',"""early 13 Hali boshlanmagan order yopilishi va arxiv.
earlyrun 64 Oxirgi rulongacha kutib, tarix va outputni saqlaydi.
earlyf 114 Frozen va paused da original event saqlanadi.
earlynote 136 Pending freeze upgrade va comment.
freeze 233 Freeze request, worker safe stop va keyingi blok.
freezew 431 Boshqa ijrochi ish egasini o‘zgartirmasdan to‘xtatadi.
freezeb 512 Qisman safe stop output rad, o‘zgarish yo‘q.
freezeissue 657 Muammo bilan freeze va unfreeze dan keyingi tekshiruv.
freezelate 984 Bekor qilingan freeze request eski pause so‘rovini rad qiladi.
freezep 1061 Paused ish muzlaydi, unfreeze navbat oxiriga qo‘yadi.
freezed 1356 Detached muzlatish → yechish → qayta muzlatish.
del 1547 O‘chirish to‘siqlari birga qaytariladi.
delhead 1775 Hali ishlanmagan birinchi order ham blok.
delmat 1865 Material avtomatik uzilmaydi.
delop 1948 Opening WIP borida o‘chirish blok.
freezemold 1994 To‘liq freeze qolipni bo‘shatadi. Resume qayta olish talab qiladi.
freezeg 2256 Global freeze va rang sinovi.
freezenew 2321 Global hold bajarilmagan ishni yaratmaydi.""",'memory')
group('e:src/http/admin_route_tests/completion_requests',"""request 4 Nol chiqim yangi so‘rov, o‘z-o‘zidan yakunlamaydi.
request0 118 Nol ko‘rsatkichga sabab kerak.
approve 246 Approved order issue tarixi bilan yopiladi.""",'http')
tst('reject','e:src/http/admin_route_tests/completion_rejections',4,'Rejected qaror ijrochiga yetkaziladi.','http')

cover('queue.pending.start session.empty.start',vsx='qflow qsource tmpurgent qmulti qclaim',ng='qqr qwrong qonly tmpseq tmpdown',g='tmpfree qoptional qmaterial',r='csok')
cover('queue.print_preflight.start',vg='qpre tmppre')
cover('queue.pending.start',vg='qa qa2',ng='qstartbusy qfirst qpre')
cover('queue.in_progress.pause session.active.pause',vsx='qflow qsource tmpcycle',ng='tmpcycle',h='qsource')
cover('queue.in_progress.detach session.active.detach',vsx='qdetach qmulti tmpurgent',h='qmulti',b='qaba',g='qclose')
cover('queue.in_progress.handoff session.active.handoff queue.paused.remove_roll session.paused.remove_roll',vsx='qhand qcold')
cover('queue.paused.resume session.paused.resume',vsxh='qsource qflow qrez qlamrs qoprs',ng='qnoresume qlamno',r='rcbad')
cover('session.roll_detached.resume queue.paused.resume',vsx='qdetach qmulti qused qdone rpowner rprm',ng='qbusy trbusy',r='rprepeat')
cover('queue.paused.resume',ng='qfirst')
cover('queue.frozen.resume',n='qfreeze')
cover('queue.pending.resume session.paused.resume',vsx='trpend')
cover('session.active.resume queue.in_progress.resume',nd='qmulti')
cover('queue.in_progress.merge',v='qmerge')
cover('queue.pending.merge',n='qmerge')
cover('session.active.merge queue.in_progress.merge',vsx='scanmerge scanlater')
cover('queue.in_progress.roll_complete session.active.roll_complete',vsx='tmprezka qgoods',h='tmprezka')
cover('queue.in_progress.complete session.active.complete',vsx='qflow qmulti qsource',h='qsource qmulti',ng='request0')
cover('queue.in_progress.complete_more session.active.complete_more',vsxh='qmore')
cover('queue.paused.close_detached session.roll_detached.close_detached',vsxh='qclose',ngb='qaba',d='qclose')
cover('queue.completed.close_detached session.completed.close_detached',nd='qclose')
cover('queue.in_progress.request_complete',vs='request request0 approve reject',ng='request0')
cover('queue.in_progress.freeze session.active.freeze',vsx='freeze freezew freezeissue',ng='freezeb freezelate',h='freezew')
cover('queue.paused.admin_freeze session.paused.admin_freeze',vsx='freezep',r='freezep')
cover('session.roll_detached.admin_freeze queue.pending.admin_freeze',vsxr='freezed')
cover('queue.frozen.unfreeze session.frozen.unfreeze',vsxr='freezep freezed trpend',g='freezemold')
cover('queue.paused.transfer session.paused.transfer',vsxh='qtransfer trtemp trinput',d='trretry',g='trbusy')
cover('session.roll_detached.transfer',vsxh='trdet')
cover('queue.pending.transfer',vsxdh='trpend',ng='trbad')
cover('queue.in_progress.temporary session.active.temporary',vsxdh='tmpurgent tmpcycle pgtemp',g='tmpguard tmprezka',n='tmpguard pgstale pght',b='tmpclock')
cover('queue.paused.resume_temp session.paused.resume_temp',vsxh='tmpurgent tmpcycle tmprezka',ng='tmpurgent tmpseq pgtempraw',d='tmpcycle',b='tmpclock')
cover('queue.in_progress.re_pause session.active.re_pause',vrsxh='rpowner rprm rprepeat',ng='rpnegative rpowner rprm rpapi',d='rprepeat',b='rprace')
cover('session.active.re_pause_plain',vsr='rcbad')
cover('queue.in_progress.cancel_start session.active.cancel_start',vrsxdh='csok csraw',ng='csbad csok',b='cslabels',x='csopening')
cover('queue.completed.reopen session.completed.reopen',vrsxdh='reok rcok',g='rerm reother',ng='rebad reop reowned',b='relam repeer rezero refilm',x='reraw reframe')
cover('queue.paused.reclose session.paused.reclose',vrsxdh='rcok',ng='rcbad rcreport',b='rcrace rcrem',x='rerm')
cover('queue.paused.reclose_more',vrsx='rcpend')
cover('queue.in_progress.return_last session.active.return_last',vrsxh='scanmerge scanopening cslabels',ng='scanout scanother',d='scanmerge')
pair('qa qflow','queue.pending.start queue.in_progress.pause queue.paused.resume queue.in_progress.complete')
pair('qflow qsource','session.empty.start session.active.pause session.paused.resume session.active.complete')
pair('qmulti','session.empty.start session.active.detach session.roll_detached.resume session.active.detach session.roll_detached.resume session.active.complete')
pair('qmulti','queue.pending.start queue.in_progress.detach queue.paused.resume queue.in_progress.detach queue.paused.resume queue.in_progress.complete')
pair('tmpcycle','session.empty.start session.active.temporary session.paused.resume_temp session.active.temporary session.paused.resume_temp session.active.pause session.paused.resume')
pair('tmpcycle','queue.pending.start queue.in_progress.temporary queue.paused.resume_temp queue.in_progress.temporary queue.paused.resume_temp queue.in_progress.pause queue.paused.resume')
pair('tmprezka','session.empty.start session.active.roll_complete session.active.temporary session.paused.resume_temp')
pair('tmprezka','queue.pending.start queue.in_progress.roll_complete queue.in_progress.temporary queue.paused.resume_temp')
pair('csok','session.empty.start session.active.cancel_start session.empty.start')
pair('csok','queue.pending.start queue.in_progress.cancel_start queue.pending.start')
pair('rprepeat','session.active.detach session.roll_detached.resume session.active.re_pause session.roll_detached.resume')
pair('rprepeat','queue.in_progress.detach queue.paused.resume queue.in_progress.re_pause queue.paused.resume')
pair('rcbad','session.completed.reopen session.paused.resume session.active.re_pause_plain')
pair('rcok','session.completed.reopen session.paused.reclose session.completed.reopen')
pair('reextra','session.completed.reopen session.paused.resume session.active.complete session.completed.reopen')
pair('qmore','queue.pending.start queue.in_progress.complete_more queue.pending.start')
pair('trtemp','session.empty.start session.active.temporary session.paused.transfer session.paused.resume_temp')
pair('trdet','session.active.detach session.roll_detached.transfer session.paused.resume')
pair('trpend','queue.frozen.unfreeze queue.pending.transfer queue.pending.resume')
pair('qclose','session.active.detach session.roll_detached.close_detached')
pair('qhand','session.active.handoff session.paused.remove_roll session.roll_detached.resume')
pair('scanmerge','session.empty.start session.active.merge')
pair('qmerge','queue.pending.start queue.in_progress.merge')
pair('request','queue.pending.start queue.in_progress.request_complete')
pair('freezed','session.roll_detached.admin_freeze session.frozen.unfreeze session.paused.admin_freeze')
