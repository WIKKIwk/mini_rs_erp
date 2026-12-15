# Production State Machine — saqlangan oraliq natija

**2026-12-15. Foydalanuvchi so‘roviga ko‘ra ish to‘xtatildi.** Oxirgi kiritilgan qism [54b_live.py](_audit/54b_live.py). Joriy holat shu bo‘limda, undan pastdagi sanog‘lar oldingi bosqichlarga tegishli.

## Saqlangan ish

- 1–5. [Oraliq JSON model](models/production.checkpoint.json) ichida 97 obyekt, 364 asosiy holat, 179 qo‘shimcha belgi, 672 amal, 316 guard bor. 3 039 matritsa satridan 49 ALLOWED, 1 142 CONDITIONAL, 880 DENIED, 913 NOT_APPLICABLE, 54 UNKNOWN va 1 CONFLICT. Bular joriy inventar sonlari. Bir amal bir nechta shartli natija berishi mumkin.
- 6–9. 131 ta obyektlararo bog‘lanish, 68 invariant, 32 ta qaytarish tahlili, 36 ta istisno tekshiruvi, 67 ssenariy va 73 ta Given/When/Then yozuvi saqlandi. JSONdagi `issues` bo‘limida 23 CONFLICT, 6 IMPLEMENTED, 4 UNKNOWN bor. Ushbu 33 yozuvni tasdiqlangan nuqsonlar soni deb talqin qilib bo‘lmaydi. Egaga 19 savol `questions` bo‘limida.
- 10. 162 ta UI/API yoki ichki oqim solishtirildi. Oxirgi qismda ishlab chiqarish joyi va apparat guruhlari, AASX, Rezka hisoboti, navbatning cache, replay va live holatlari qayd etildi. Manbalar ERP `src/core/factory_locations_parts`, `src/db/postgres_factory_location.rs`, `src/http/handlers/admin/production_maps` va V2 `lib/src/features/production/presentation/orders/sync`. Asosiy manbalar `refs` orqali commit, fayl va qator bilan topiladi.
- 11. [26 ta avvalgi test logi](test-coverage/runs/) bo‘yicha ERPda 748 ta test bajarilishi muvaffaqiyatli, 0 xato, 2 ignored. Oldindan qurilgan Rust test binarlari ishlatilgan. Binarning aynan qaysi commitdan qurilgani isbotlanmagan. Oxirgi tekshiruvlardagi kutubxona SHA256 `7b9af154a072b28adffeb06b8659c2344366994ae63680a701a537c4da0f0fdb`, temporary_pause SHA256 `c40eb2036c6f91f4319b77839c1a33a93979533c345cb9861a8718080498ce37`. V2, PostgreSQL va real qurilma sinovlari bajarilmadi.
- 13–14. [Yig‘uvchi](_audit/base.py) va [dastlabki bog‘lanish tekshiruvi](_audit/98_check.py) ishladi. JSON o‘qildi, avvalgi bo‘limlar saqlandi, `links` va `pairs` qo‘shildi. Bu to‘liq validatsiya yoki biznes qoidalari isboti emas.

## Qayerdan davom etish kerak

1. **11-bosqich, testlarni bog‘lash.** Oxirgi kichik amal `base.py` ichidagi `whichrev` orqali qo‘shimcha test manbalarini ajratish bo‘ldi. Asosiy ERP va V2 commitlari quyida. Qo‘shimcha ERP `8f1db4490ef62a9dd2ceff5ccb17351d8719073b`, V2 `5487c38bc36dc87939d5d933c29f602477584c51`. Shu kesimlardan ERP `src/core/production_map/tests/cross_role/`, `src/http/admin_route_tests/queue_progress/cross_role.rs`, `tests/{cancel_start,resume_re_pause,temporary_pause,work_reactivation}/cross_role.rs`, `tests/temporary_pause/cut_handoff.rs`, V2 `test/cross_role/` va `test/admin_production_map_cross_role_test_part.dart` testlarini mavjud o‘tishlarga bog‘lash hali bajarilmagan. Avval `SEQ-CHANGE` dagi eski qamrov izohini tekshirish kerak. Tegishli loglar `erp-cross-resume.txt`, `erp-cross-strict.txt`, `erp-cut-handoff.txt` va `erp-router.txt`.
2. Modeldagi 1 350 ta test havolasi va 319 ta juftlik yozuvi takrorlardan tozalanmagan. `tests[].result` hali loglar bilan birlashtirilmagan, `NOT_RUN` boshlang‘ich qiymat. Test mavjudligi, bajarilish va qamrov foizi alohida hisoblanishi kerak. 748 raqamidan qamrov chiqarilmaydi.
3. 12–15. Mermaid diagrammalari, yakuniy model va CSV matritsalar, to‘liq validator, dalillarni yakuniy solishtirish, README, INDEX, METHODOLOGY hamda yakuniy hisobot qolgan. Inventarning to‘liqligi, muammolarning real tizimda takrorlanishi va UNKNOWN holatlar tasdiqlanmagan.

## Oraliq modelni tiklash

JSONni o‘qish uchun kodni ishga tushirish shart emas. Manba yozuvlari [\_audit](_audit/) ichida, `01_core.py` dan `54b_live.py` gacha. Yig‘uvchi raqamli fayllarni tartib bilan o‘qiydi. Qo‘lda kiritiladigan o‘zgarishlarni shu fayllarga yozish kerak, aks holda qayta yig‘ishda yo‘qoladi. Samsungdagi ikki checkout va yuqoridagi commitlar kerak. ERP ildizidan, faqat keyingi ish vaqtida quyidagi buyruqlar ishlatiladi.

```sh
A=docs/production-state-machine
test -f "$A/_audit/erp.json.gz" || python3 -B "$A/_audit/erp_cache.py"
python3 -B "$A/_audit/base.py"
```

Manba nusxalari va vaqtinchalik qidiruv indekslari Gitga kiritilmaydi. V2 manbalari kerak bo‘lganda uning checkoutidan Git orqali o‘qiladi. Production kodi, mavjud testlar, DB va AGENTS.md o‘zgartirilmadi.

## Oldingi bosqichlar jurnali

2026-12-15. Asosiy manbalar ERP `0003235af4b9e2707efc8d616ae77167cc4dbecd` va V2 `1fb0c64400c50f84320098a62c555aba03ee728c`. Har ikkala indeks uchun freshness refresh OK. Kirish nuqtalari — src/http/router/mobile, src/core/production_map, src/db/postgres_production_map, migrations/postgres, src/core/preparation_parts, V2 lib/src/features va test.

1. Obyektlar inventari. Jarayonda. Rollar, buyruqlar, persistensiya va o‘qish modellari chegaralari aniqlandi.
2. Holatlar. Jarayonda. Queue, run, input, progress va lifecycle turlari tekshirildi. Smena worker group atributi, mustaqil shift session hali aniqlanmadi.
3–9. O‘tishlar, shartlar, sikllar, bog‘liqlik, invariant, qaytarish va noto‘g‘ri holatlar ochiq.
10–15. V2, testlar, diagrammalar, model, validatsiya va yakuniy hisobot ochiq.

Faol tizim, ma’lumotlar bazasi va boshqa auditlar ushbu tekshiruvga jalb qilinmaydi.
## 01. Ijro va boshqaruv kesimi

1–5. src/core/production_map/{queue,progress_session,order_control,stage_execution,reactivation,cancel_start,re_pause,temporary_pause}, src/db/postgres_production_map va HTTP queue_action oilasi ko‘rildi. Order, stage, queue, session, control, freeze request va issue request asosiy holatlar bilan yozildi. 01–15 misollar va uchta qo‘shimcha zanjir ajratildi.

6–9. Sessiondan bog‘lanishlar, kompensatsiya, yopiq status yozuvchisi, approval va aralash role freeze bo‘yicha dalil hamda savollar yozildi. Keyingi kesimlarda tomonlarning ikkinchi obyektlari to‘ldiriladi.

11. Ikki oldindan yig‘ilgan ERP test binari bo‘yicha 488 + 17 o‘tgan, ikki benchmark o'tkazib yuborilgan. To‘liq oqim va qisman fixture ajratiladi. PG testlarini ishga tushirish rejalashtirilmagan.

Navbatda uskuna, smena, tayinlov, xarita, xomashyo, WIP/QR, yakun, tayyorlov, boshqa chegaralar, V2, diagrammalar va modelni yakuniy tekshirish. Ochiq savollar orasida rezka master uchun qaytarish doirasi va kechikkan approval bor.
## 02. Uskuna, navbat va ijrochi

src/core/production_map/{capacity,print_preflight,sequence_move,transfer,participants}, tegishli postgres_production_map qismlari, apparat kontrakti, authz, worker_groups, admin/rezka_master, admin/system va workers yo‘llari o‘rganildi. Reservation, downtime, apparat, tartib, routing, assignment va smena inventari kengaytirildi. 20–22 misollar, guruh va scope savollari qo‘shildi. 79 yordamchi modul hamda to‘rtta worker testining izolyatsiyalangan natijasi runs ichida. Worker reassign va o‘chirishning turlicha guardlari, reja muqobilga tushganidagi retry masalasi qayd etildi.

Keyingi kesim xarita, WIP, scan, output, sarf va 16–19 ketma-ketliklar. V2 parity, tayyorlov va qolgan modullar, yakuniy render va validator hali ochiq.

## 03. Xarita, WIP va QR

Xarita, draft, Telegram kirimi, stage tanlovi, legacy va source opening, intake, production batch, rezka cycle, partial roll, input link, scan receipt, warehouse chegarasi tekshirildi. Asosiy manbalar src/core/production_map/{service_opening_wip,progress_session,wip,wip_route,scanned_wip}, src/db/postgres_production_map/{progress,scanned_wip,warehouse_wip,reactivation_parts}, tegishli mobile router va production_maps handlerlari. 16–17 misollar, Merge ortidagi qaytarish va eskirgan QR zanjirlari yozildi. Qarama-qarshiliklar orasida partial ro‘yxat bilan approval va finished-goods qabul shartlari bor. Peremotka chiqishi ochiq.

Izolyatsiyalangan 16 ta order, 9 ta rezka va 4 ta warehouse testi qo‘shildi. Keyingi kesim paddon, xomashyo, sarf, 18–19, qoldiq, qolip va chiqindi. Tayyorlov, boshqa rollar, V2 va hisob-kitoblar alohida davom etadi.

## 04. Paddon va xomashyo

src/core/production_map/{paddon,materials}, postgres_production_map/{paddon,materials,worker_material_use,material_link_requests}, raw_materials, postgres_raw_material_events, postgres_inventory_movements, rps_batch, metalayzer, crates/mini_rs_gscale_domain o‘rganildi. 18 va 19 misollarda usage_started, consumption_posted va qaytarish ajratildi. Misollarning 22 tasi modelda bor. Fizik joy va ombor rezervi, operator receipt, RPS strict va parallel print, assignment va material so‘rovi yozildi. Bir xil moverga yangi tanlov va kechikkan kirim xatosi bo‘yicha savol bor.

15 material, 17 Gscale va 14 inventory/catalog testi o‘tdi. Hozirgacha 663 ta o‘tgan test, ikki o‘tkazib yuborilgan benchmark. Barcha PASS lar alohida scenario qamrovi degani emas. Keyingi ish split, qoldiq, tayyorlov, qolip, chiqindi va yon oqimlar. Keyin V2 mosligi, model, diagramma va validatsiya.


## 05. Qirqish, qoldiq, chiqindi va bo‘yoq

postgres_raw_material_split, Gscale XP, raw unit, production_map/astatka, layer_remainder, postgres_waste_bins hamda returned_paint va queue_action_completion_support ko‘rildi. Splitdagi manba va bola identifikatorlari, qoldiq uchun uch manba, savatdagi ochiq sikl, qo‘lda qoplash va reset ajratildi. Bo‘yoqda bir apparatdagi takroriy Finish va JSON havolasi uchun ochiq savol bor. Izolyatsiyada splitdan 2, qoldiqdan 4, waste hisobidan 1 test o‘tdi. Jami 670.

## 06. Qolip huquqi

core/qolip, production_map/qolip, postgres_qolip/checkouts, postgres_production_map/qolip va admin/production_maps/qolip_validation. Faol lock, fizik berish, qaytarish, metadata, revision, release, Resume tekshirildi. Katalog-only preview va commit mezonlari farqlanadi. Parallel ishda tests/resume_re_pause.rs qatorlari siljigani uchun havolalar bevosita yuqoridagi commit obyektlaridan olinmoqda. Keyingi kesim qolip saqlash, peredelka va metraj, tayyorlov va jurnal. So‘ng V2 mosligi va yakuniy bosqichlar.

## 07. Qolip saqlash, yo‘l, ta’minot

postgres_qolip/{paddons,reworks,mileage,management,product_transfer}, 0165–0166, 0173–0174, admin/rezka_master, production_map/flexo_lak, postgres_mini_order/order_edit, supply_tasks va postgres_order_reset_parts ko‘rildi. QP archive/restore va visit, metraj, roll selection token, nullable flaglar, emergency reset FK va supply partial ajratildi. Bitta mijoz/layout testi qo‘shildi, 671 PASS. 66 obyekt, 259 asosiy holat. V2 hali yakunlanmagan. Ochiq savollar — qatlamli order uchun tayyorlik va boshqa omborga o‘tgan qolipning home qiymati. Keyingi bosqich tayyorlov jamoasi, kesish, retsept, zaxira va jurnal.

## 08. Tayyorlov, bichim va jurnal

src/db/postgres_preparation, postgres_preparation_parts, core/preparation va preparation_parts, handlers/preparation, production_journal.sql, migrations 0093, 0119, 0158–0160, 0188–0191, 0198–0203, 0214, 0227–0241 orasidagi tegishli fayllar o‘rganildi. A’zolik, voris master, apparat, formula va order pin, FIFO, meros stock, kirim reversali, bichimning ikki holat o‘qi, batch/roll eslatmalari hamda sync ajratildi. Bitta muammo shu kesimga taalluqli. Cancel qilingan pending ish worker queue dan chiqsa ham order jurnalida active hisobida qoladi. Katalog versiyasi va order retsepti farq qilsa qaysi biri asos bo‘lishi ochiq. Formula, ulush, nom va kg taxminidan 8 test o‘tdi.

## 09. Qatlam hisoblagichi

postgres_production_map/layer_roll_readings.rs, handlers/admin/production_maps/layer_roll_readings.rs, 0217 va 0218, formula/runtime_mix.rs, formula/scan_plan.rs, cancel_start.rs ko‘rildi. Assigned replacement yakuniy counter bera olishi, Cancel Startda rev=1 va rev>1, completed UPDATE uchun final counter va o‘zgarmas GSM tekshirildi. 20 domen testi o‘tdi. Jami 699 PASS, ikki benchmark ignored. PostgreSQL sinovlari bajarilmadi. ERPdagi modullar bo‘yicha yakuniy chegaralarni tekshirish, V2 bo‘yicha barcha amallarni solishtirish, qamrov, diagramma, model, validator va yakuniy hisobot oldinda.


## 10. ERP va V2 kesimida birinchi solishtirish

lib/src/features/production/presentation/orders ichidagi worker, detail, transfer, sync hamda core/api/admin endpointlari ERP routeri, progress_session va PostgreSQL adapterlari bilan solishtirildi. 70 oqim izlandi. Navbat tanlovi, ta’minot chaqiruvi va laminatsiya yorliq flaglari ham ajratildi. Worker QR active lookup holatlariga peremotka kirmagan. Paddon ro‘yxat va QR orqali turlicha tanlanadi. Legacy API klienti bo‘lib, UI qo‘llanishi topilmagan yo‘llar alohida qayd etildi. Materiallar, ombor bilan almashinuv, qolip, chiqindi, tayyorlov va jurnalning V2 qismi, test hisoblari hamda yakuniy artefaktlar davom etmoqda.

## 11. V2 xaritalash natijasi va testlar kesimi

Material taqsimoti, transfer, RPS, legacy repack, chiqindi, bo‘yoq, qolip, blok va katak QR, tayyorlov jamoasi va login, pending operatsiya, retsept kutubxonasi, bichim va jurnal bo‘yicha marshrut hamda UI tekshirildi. Oraliq hisobda 94 obyekt, 354 asosiy predikat va 176 qo‘shimcha belgi, 656 amal, 2980 satr, 156 UI/API yoki ichki oqim. Masalan, V2 umumiy pending kartasi alohida saqlanadigan reversal va GScale simple turlarini umumiy dispatcherga yuborganda ular rad etiladi. ERPda meros bichim freeze guardi UIga qaraganda qattiqroq. Ochiq savollar va taxminlar alohida saqlanmoqda.

Tekshirilgan yangi manbalar — lib/src/core/api/{admin,gscale,preparation,qolip,waste,boyoqchi}, lib/src/features/{production,inventory,preparation,qolip,waste,boyoqchi}, src/http/handlers/{preparation,qolip_parts,waste.rs}, src/db/postgres_{qolip,warehouse_impl_parts,preparation} va tegishli testlar. Keyingi ishlar — qolgan route yuzasini qayta tekshirish, parallel qo‘shilgan testlarning commit kesimi, testlar va dalillar deduplikatsiyasi, qamrov va tuzilma nazorati. PostgreSQL, amaldagi qurilma, server va haqiqiy printer tekshiruvdan tashqarida.
