# Nomuvofiqlik va alohida nazorat farqlari

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Jami **7 ta tasdiqlangan tafovut**. Bir xil ildiz sabab nechta xodim yo‘liga ta’sir qilishidan qat’i nazar bir marta sanaldi. F3 amalda ikki marta takrorlandi. F1, F2, F6, F7, F8, F9 uchun ziddiyat kod, shartnoma yoki testlar orasida. Bu oltita holat ishlayotgan mahsulotda boshidan oxirigacha takrorlanmadi. Ularda qaysi qatlamni o‘zgartirish kerakligi hali biznes qaroridir. F4 va F5 muhim, lekin ikki vakolat orasidagi farqning o‘zi xato ekanini isbotlamaydi.

| Kalit | Mavzu | Kesim | Qanday dalil | Ta’sirlangan ID | Hisob |
|---|---|---|---|---|---|
| [F1](#f1) | Cut Startni o‘zi bekor qilayotgan master | R1 → R1 | Yozma qoida va saqlash | 1 | 1 |
| [F2](#f2) | Master skanida yangi WIP kvitansiyasi hosil bo‘lmaydi | R1 → R1 yoki R1 → A1 | Yozma qoida va saqlash | 6 | 1 |
| [F3](#f3) | Cutga biriktirilgan A uchun boshqa apparat detaili | A1 → A1 | Takrorlangan test va server | 1 | 1 |
| [F4](#f4) | Faol Cut assignmentini olib tashlash ikki yo‘lda farqlanadi | R1 → A1 va D1/G1 → A1 | Nazorat farqi | 2 | Alohida |
| [F5](#f5) | T uchun material bog‘lash va yechish doiralari | P1 → T1 yoki T1 → T2 | Nazorat farqi | 2 | Alohida |
| [F6](#f6) | I uchun kundalik astatka oynasi va ERP filtri | I1 → I1 | V2 va ERP test shartlari | 6 | 1 |
| [F7](#f7) | Masterga ko‘rsatiladigan chiqindi qutisi yo‘li | A1 yoki C1 → R1 | V2 va mobil router | 17 | 1 |
| [F8](#f8) | I ning jonli bichim navbatiga ulanishi | T1 → I1 yoki I1 → I2 | V2 va mobil router | 3 | 1 |
| [F9](#f9) | Opening WIP talab qilingan Cut kartasida lookup | D1/G1 → R1 | V2 va mobil router | 2 | 1 |


## F1

**Cut Startni o‘zi bekor qilayotgan master** · P0 · R1 → R1

Cut operatori tegilmagan WIP Startni qaytarishi tasvirlangan. V2 control bo‘lsa buyruqni beradi. HTTP operatorni qabul qiladi. Domen control o‘qiyotganda ikkala rolni tan oladi.

Start hodisasidagi rol principal orqali yoziladi. Cut uchun cancel_start_supported bo‘lishi mumkin. before_start_tx esa session.worker_role qiymati aparatchi bo‘lmasa None qaytaradi. Bunday yangi R sessiyasida control uchun boshlang‘ich nusxa yo‘q.

**Ajratuvchi sinov** · A1 va R1 uchun bitta mos orderning ikki alohida nusxasi. O‘sha bitta ishlatilmagan WIP bilan Start qiling. Control, original QR, usage va schedule nusxasini solishtiring. Avvalgi materialni ikkinchi marta sarflamang. Masterga bu huquq berilishi Q3.

**Isbot chegarasi** · Statik. PG bajarilmadi. A testi R uchun tasdiq bermaydi.

[`cancel-start` · cancel-start.md:3](../../../docs/cancel-start.md#L3) · [`cancel-start` · cancel-start.md:18](../../../docs/cancel-start.md#L18) · [`_workerCancelStartControl` · cancel_start.dart:16](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L16) · [`production_map_cancel_start` · cancel_start.rs:19](../../../src/http/handlers/admin/production_maps/cancel_start.rs#L19) · [`control` · cancel_start.rs:32](../../../src/core/production_map/cancel_start.rs#L32) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:466](../../../src/core/production_map/queue/execution.rs#L466) · [`queue_action_actor` · ambiguous_raw_material_apparatuses.rs:27](../../../src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs#L27) · [`build_started_progress` · build_started_progress.rs:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`before_start_tx` · checkpoint.rs:137](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L137) · [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` · cancel_start.rs:226](../../../tests/cancel_start.rs#L226)

[CR-CANCEL-006](../operations/01-sessiya.md#cr-cancel-006)

## F2

**Master skanida yangi WIP kvitansiyasi hosil bo‘lmaydi** · P0 · R1 → R1 yoki R1 → A1

Skan hujjatida har bir muvaffaqiyatli Start, Merge va yangi kirimli Resume bir tranzaksiyada oldingi va keyingi holatni saqlashi aytilgan. R Cutda shu ishlarni bajarishi mumkin.

before_claim_tx hodisa roli aparatchi bo‘lmasa yozishni tashlab ketadi. Eski session linkidan history qatori yig‘ilishi mumkin. U haqiqiy before_json o‘rnini bosa olmaydi. Ishonchli eski Start nusxasi ham bo‘lmasa qaytarish vakolati tiklanmaydi.

**Ajratuvchi sinov** · Bitta QRga claim soni, input row, historical link, return_token, consumption va eski manzilni alohida tekshiring. R ning real birinchi va keyingi Merge kirimini ajrating. F1 Startni butunlay bekor qilishga, F2 har bir inputga taalluqli.

**Isbot chegarasi** · Statik. Tarix doimo bo‘sh degan xulosa chiqarilmadi. PG bajarilmadi.

[`scanned-wip-inputs` · scanned-wip-inputs.md:3](../../../docs/scanned-wip-inputs.md#L3) · [`scanned-wip-inputs` · scanned-wip-inputs.md:15](../../../docs/scanned-wip-inputs.md#L15) · [`SQL · 0184_scanned_wip_inputs` · 0184_scanned_wip_inputs.sql:3](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) · [`queue_action_actor` · ambiguous_raw_material_apparatuses.rs:27](../../../src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs#L27) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`before_claim_tx` · scanned_wip.rs:66](../../../src/db/postgres_production_map/scanned_wip.rs#L66) · [`after_claim_tx` · scanned_wip.rs:107](../../../src/db/postgres_production_map/scanned_wip.rs#L107) · [`history_tx` · scanned_wip.rs:175](../../../src/db/postgres_production_map/scanned_wip.rs#L175) · [`history_tx` · scanned_wip.rs:205](../../../src/db/postgres_production_map/scanned_wip.rs#L205) · [`project` · scanned_wip.rs:436](../../../src/db/postgres_production_map/scanned_wip.rs#L436) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184) · [`scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` · scanned_wip.rs:362](../../../tests/cancel_start/scanned_wip.rs#L362)

[CR-SCANHISTORY-004](../operations/01-sessiya.md#cr-scanhistory-004), [CR-SCANHISTORY-005](../operations/01-sessiya.md#cr-scanhistory-005), [CR-SCANHISTORY-006](../operations/01-sessiya.md#cr-scanhistory-006), [CR-RETURN-009](../operations/01-sessiya.md#cr-return-009), [CR-MERGE-002](../operations/04-wip.md#cr-merge-002), [CR-SPLICEBACK-006](../operations/04-wip.md#cr-spliceback-006)

## F3

**Cutga biriktirilgan A uchun boshqa apparat detaili** · P1 · A1 → A1

worker_show_all_apparatus_tabs yoqilganda asset-010 ga biriktirilgan window-worker uchun asset-007 va zakaz-unrelated detaili testda 200 bo‘lishi kerak.

show_all_worker_apparatus Cut biriktirilgan apparatlar orasida bo‘lsa false qaytaradi. read_detail ushbu holatda assignment yo‘qligi uchun 403 qaytaradi. Test 301-qatorda ikki marta to‘xtadi.

**Ajratuvchi sinov** · GET sequence da worker_scope=true va detail=true. Avval o‘z orderi 200, boshqa apparat bayroq o‘chiq paytda 403. Keyin bayroqni yoqib aynan o‘sha GET ni takrorlang. Yozuv bo‘lmasin. Mahsulot uchun kerakli variant Q9.

**Isbot chegarasi** · E02 va E02R. Kutilgan 200, kuzatilgan 403. Bu 1 ta noyob test xatosi.

[`show_all_worker_apparatus` · app.rs:160](../../../src/app.rs#L160) · [`show_all_worker_apparatus` · app.rs:174](../../../src/app.rs#L174) · [`read_detail` · worker_snapshot.rs:260](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L260) · [`read_detail` · worker_snapshot.rs:269](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L269) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:339](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L339) · [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:301](../../../tests/worker_queue_window/worker_list.rs#L301)

[CR-DETAIL-003](../operations/02-bosqich.md#cr-detail-003)

## F4

**Faol Cut assignmentini olib tashlash ikki yo‘lda farqlanadi** · P0 · R1 → A1 va D1/G1 → A1

Maxsus workers PUT ilgari saqlangan to‘plamni, faol Cutlarni va olib tashlanadigan uskunada aynan shu ishchining active run holatini tekshiradi.

Umumiy role assignment upsert yo‘lida target va ruxsat tekshiriladi. Kamida boshqa yaroqli ID qolganida xuddi shu active-run to‘sig‘i topilmadi. D/G ning vakolatli istisnosi bo‘lishi mumkin.

**Ajratuvchi sinov** · A1 ikki uskunada, birida active, A2 shu uskunada faqat paused. Har ikkala boshqaruv yo‘lida bitta IDni olib tashlab assignment, keyingi worker control va sessiya egasini solishtiring. Q8.

**Isbot chegarasi** · Maxsus yo‘l testi o‘tdi. Umumiy yo‘lda bir xil obyektdagi tajriba bajarilmadi. Mahsulot ziddiyatlari soniga kirmaydi.

[`assign_worker` · rezka_master.rs:274](../../../src/http/handlers/admin/rezka_master.rs#L274) · [`assign_worker` · rezka_master.rs:289](../../../src/http/handlers/admin/rezka_master.rs#L289) · [`role_assignments` · roles.rs:89](../../../src/http/handlers/admin/system/roles.rs#L89) · [`role_assignments` · roles.rs:121](../../../src/http/handlers/admin/system/roles.rs#L121) · [`upsert_role_assignment` · roles.rs:62](../../../src/core/admin/service/roles.rs#L62) · [`normalize_role_assignment` · normalize.rs:64](../../../src/core/authz/normalize.rs#L64) · [`reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` · rezka_master.rs:364](../../../src/http/admin_route_tests/rezka_master.rs#L364)

[CR-MACHINE-010](../operations/02-bosqich.md#cr-machine-010), [CR-MACHINE-011](../operations/02-bosqich.md#cr-machine-011)

## F5

**T uchun material bog‘lash va yechish doiralari** · P0 · P1 → T1 yoki T1 → T2

Bog‘lash uchun tayyorlov orderiga mas’uliyat va xomashyo ombori tekshiriladi. Material ta’minotchisi uchun yechishda ham warehouse, item group va apparatus qayta ko‘riladi.

T ning DELETE yo‘lida order tekshiruvidan tashqari aynan shu ombor sharti topilmadi. SQL ga order va barcode beriladi. Band materialni o‘chirishga umumiy cheklov saqlanadi.

**Ajratuvchi sinov** · Boshqa ombordagi available va in_use barcode bilan alohida tekshiring. Bog‘lash, yechish, event hamda A dagi keyingi ruxsatli skan ro‘yxatini qayta o‘qing. Q19.

**Isbot chegarasi** · Statik taqqoslash. T hozirgi order uchun ataylab yuqoriroq vakolatga ega bo‘lishi mumkin. Ziddiyatlar soniga kirmaydi.

[`fill_raw_material_assignment_input` · raw_material_details.rs:45](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L45) · [`raw_material_unlink_stock_guard` · raw_material_intake_candidates.rs:297](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L297) · [`raw_material_unlink_stock_guard` · raw_material_intake_candidates.rs:307](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L307) · [`delete_raw_material_assignment` · rules.rs:226](../../../src/db/postgres_production_map/materials/rules.rs#L226)

[CR-UNLINK-021](../operations/08-material-topshirish.md#cr-unlink-021), [CR-UNLINK-022](../operations/08-material-topshirish.md#cr-unlink-022)

## F6

**I uchun kundalik astatka oynasi va ERP filtri** · P1 · I1 → I1

V2 navigatsiya va sahifasi tayyorlov ishchisini qo‘llaydi. Mock test 200 javobda metrni ko‘radi. ERP daily handleri ham shu rol uchun tayyorlov qoldig‘ini metrda o‘qiy oladi.

Oddiy bearer bilan GET /v1/mobile/waste/daily I ning middleware ro‘yxatidan o‘tmaydi. ERP route testi 403 kutadi. I ga berilgan /preparation/cutting/daily boshqa endpoint.

**Ajratuvchi sinov** · I1 oldin bichim qilgan bo‘lsin. V2 dagi aynan waste/daily, cutting/daily va A1 ning kg yo‘lini alohida chaqiring. Birlik va role/ref filtri, o‘qishda yangi yozuv yo‘qligi tekshirilsin. Q24.

**Isbot chegarasi** · V3 dagi mock o‘tdi. ERP PG testi o‘qildi. I bilan real qo‘shma chaqiruv bajarilmadi.

[`allows` · route_access.dart:32](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L32) · [`PreparationWorkerTab` · preparation_navigation.dart:20](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_navigation.dart#L20) · [`_load` · worker_daily_waste_screen.dart:36](../../../../accord_mobile_v2/lib/src/features/waste/presentation/worker_daily_waste_screen.dart#L36) · [`workerDailyWaste` · mobile_api_waste.dart:255](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L255) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:65](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L65) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`daily` · waste.rs:273](../../../src/http/handlers/waste.rs#L273) · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:691](../../../src/http/admin_route_tests/preparation_orders.rs#L691) · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:702](../../../src/http/admin_route_tests/preparation_orders.rs#L702)

[CR-DAILYWASTE-003](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-003), [CR-DAILYWASTE-039](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-039), [CR-DAILYWASTE-040](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-040), [CR-DAILYWASTE-041](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-041), [CR-DAILYWASTE-042](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-042), [CR-DAILYWASTE-043](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-043)

## F7

**Masterga ko‘rsatiladigan chiqindi qutisi yo‘li** · P1 · A1 yoki C1 → R1

Faol Cutga ega R operator sifatida worker kartasini oladi. Waste operator ekrani active va keyingi quti amallarini so‘raydi. Handler operator capability uchun R ni ham taniydi.

Mobil filtrda R uchun /waste/bins yo‘llari yo‘q. Bearer bilan shu so‘rov quti holati va operator funksiyasiga yetmasdan rad qilinadi. Queue hisobotidagi chiqindi miqdori boshqa yo‘ldan yozilishi mumkin.

**Ajratuvchi sinov** · A1 ochgan va C1 sozlagan Cut qutisini R1 kartasida o‘qing. Yangi quti tanlash va topshirishda ham filter, actor, cycle va kg ni kuzating. Joriy operator hisobotidagi chiqindini alohida saqlang. Q24.

**Isbot chegarasi** · Statik. Quti mobil UI bilan ERP birgalikda ishga tushirilmadi.

[`build` · production_orders_state.dart:449](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L449) · [`build` · production_orders_state.dart:511](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L511) · [`_hasRezkaOrdersTab` · production_orders_state.dart:956](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L956) · [`build` · read_only_sheet.dart:692](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L692) · [`build` · waste_operator_screen.dart:27](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L27) · [`_refresh` · waste_operator_screen.dart:150](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L150) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`enforce_scope` · brigader.rs:34](../../../src/http/router/mobile/brigader.rs#L34) · [`allows` · rezka_master.rs:28](../../../src/http/router/mobile/rezka_master.rs#L28) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234)

[CR-BIN-034](../operations/10-boyoq-va-chiqindi.md#cr-bin-034), [CR-BIN-035](../operations/10-boyoq-va-chiqindi.md#cr-bin-035), [CR-BIN-036](../operations/10-boyoq-va-chiqindi.md#cr-bin-036), [CR-BIN-037](../operations/10-boyoq-va-chiqindi.md#cr-bin-037), [CR-BIN-041](../operations/10-boyoq-va-chiqindi.md#cr-bin-041), [CR-BIN-042](../operations/10-boyoq-va-chiqindi.md#cr-bin-042), [CR-BIN-043](../operations/10-boyoq-va-chiqindi.md#cr-bin-043), [CR-WENTRY-013](../operations/10-boyoq-va-chiqindi.md#cr-wentry-013), [CR-WENTRY-033](../operations/10-boyoq-va-chiqindi.md#cr-wentry-033), [CR-WENTRY-034](../operations/10-boyoq-va-chiqindi.md#cr-wentry-034), [CR-WENTRY-035](../operations/10-boyoq-va-chiqindi.md#cr-wentry-035), [CR-BINSWAP-023](../operations/10-boyoq-va-chiqindi.md#cr-binswap-023), [CR-BINSWAP-024](../operations/10-boyoq-va-chiqindi.md#cr-binswap-024), [CR-BINSWAP-025](../operations/10-boyoq-va-chiqindi.md#cr-binswap-025), [CR-BINSWAP-028](../operations/10-boyoq-va-chiqindi.md#cr-binswap-028), [CR-BINSWAP-029](../operations/10-boyoq-va-chiqindi.md#cr-binswap-029), [CR-BINSWAP-030](../operations/10-boyoq-va-chiqindi.md#cr-binswap-030)

## F8

**I ning jonli bichim navbatiga ulanishi** · P1 · T1 → I1 yoki I1 → I2

V2 bichim navbatida cutting live yo‘lini tayyorlaydi. Ulanishdan avval mobil mijoz POST /v1/mobile/auth/live-ticket so‘raydi. Bichim live handleri ishchi profilini tushunadi.

I bearer so‘rovi uchun ticket POST maxsus ro‘yxatda yo‘q. Tayyor LiveSession middlewaredan o‘tishi mumkin, lekin dastlabki ticket so‘rovi hali LiveSession emas. HTTP snapshot yangilanishi muvaffaqiyatli bo‘lishi mumkin.

**Ajratuvchi sinov** · T1 pending jobni o‘zgartirsin. I1 da ticket javobi, upgrade va yangi revisionni alohida qayd eting. I2 boshqa jamoada bo‘lsa delta olmasin. Alohida HTTP o‘qishini live muvaffaqiyati sifatida sanamang. Q36.

**Isbot chegarasi** · Statik. Mavjud soxta socket testi I ticket ruxsatini tasdiqlamaydi.

[`_activeWarehouse` · preparation_cutting_work_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L67) · [`PreparationCuttingLive` · preparation_cutting_live.dart:14](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_live.dart#L14) · [`preparationCuttingLive` · mobile_api_preparation_cutting.dart:62](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L62) · [`connectPrivateLive` · mobile_api_private_live.dart:64](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L64) · [`connectPrivateLive` · mobile_api_private_live.dart:88](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L88) · [`routes` · mobile.rs:16](../../../src/http/router/mobile.rs#L16) · [`authenticate` · live_auth.rs:109](../../../src/http/router/mobile/live_auth.rs#L109) · [`enforce_scope` · brigader.rs:21](../../../src/http/router/mobile/brigader.rs#L21) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`cutting_team` · cutting_work.rs:157](../../../src/http/handlers/preparation/cutting_work.rs#L157) · [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31)

[CR-LIVE-001](../operations/16-jonli-navbat.md#cr-live-001), [CR-LIVE-002](../operations/16-jonli-navbat.md#cr-live-002), [CR-LIVE-003](../operations/16-jonli-navbat.md#cr-live-003)

## F9

**Opening WIP talab qilingan Cut kartasida lookup** · P0 · D1/G1 → R1

Cut dagi control opening_wip_mode=ScanRequired bo‘lishi domen testida tasdiqlangan. V2 shu rejimda adminOpeningWipCandidates orqali POST opening-wip/lookup yuboradi. Oddiy QR topilmaganda opening-wip/qr/report ham chaqirilishi mumkin.

R ga GET opening-wip ruxsatli. Biroq POST lookup va POST qr/report master ro‘yxatida yo‘q. Shu sabab aynan bu ikki so‘rov handlergacha yetmaydi.

**Ajratuvchi sinov** · D yoki G Cutga yaroqli opening kirim yaratsin. A va R da bir xil kartani ochib GET, nomzodlar POST va QR fallbackni solishtiring. Keyingi Start variantlarini mustaqil tekshiring. Barcha Cut Startlar bloklangan degan xulosa yo‘q. Q11.

**Isbot chegarasi** · E01 dagi Cut contract testi o‘tdi. Master mobil lookup so‘rovi statik tekshirildi.

[`mixed_opening_and_production_wip_accept_either_without_consuming_the_other` · opening_wip.rs:978](../../../src/core/production_map/tests/opening_wip.rs#L978) · [`snapshot_order_action_control` · snapshot_order_action_control.rs:103](../../../src/core/production_map/queue/service_parts/snapshot_order_action_control.rs#L103) · [`_loadInputProgressBatches` · read_only_sheet.dart:3641](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3641) · [`_loadInputProgressBatches` · read_only_sheet.dart:3659](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3659) · [`_identifyWorkerWip` · wip_scan.dart:40](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L40) · [`adminOpeningWipCandidates` · mobile_api_admin_opening_wip_declarations_part_02.dart:233](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L233) · [`enforce_scope` · brigader.rs:34](../../../src/http/router/mobile/brigader.rs#L34) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`allows` · rezka_master.rs:109](../../../src/http/router/mobile/rezka_master.rs#L109) · [`production_routes` · production.rs:70](../../../src/http/router/mobile/admin_route_parts/production.rs#L70) · [`production_map_opening_wip_lookup` · opening_wip.rs:271](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L271)

[CR-OPENING-003](../operations/04-wip.md#cr-opening-003), [CR-OPENING-004](../operations/04-wip.md#cr-opening-004)

## Hisobdan tashqari ikki muhim shart

- [CR-REPACK-007](../operations/07-rulon-kesish.md#cr-repack-007) · Oddiy tuzilishda Repack saqlash porti yo‘q. Sinovda u ataylab soxta port bilan ulangan. Bu ikki konfiguratsiya mustaqil. [`build_rezka_service` · build_admin_service.rs:29](../../../src/app_parts/build_admin_service.rs#L29) · [`new` · service.rs:35](../../../src/core/rezka/service.rs#L35) · [`repack_store` · service.rs:46](../../../src/core/rezka/service.rs#L46) · [`rezka_error` · rezka.rs:219](../../../src/http/handlers/rezka.rs#L219) · [`rezka_split_creates_repack_and_prints_output_qrs` · rezka_route_tests.rs:51](../../../src/http/rezka_route_tests.rs#L51) · [`app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured` · app_tests.rs:236](../../../src/app_tests.rs#L236)
- [CR-DELIVERY-009](../operations/08-material-topshirish.md#cr-delivery-009) · R uchun raw-material-start-receipt yo‘li ruxsat ro‘yxatida yo‘q. Real Cutda hali apparatga yetkazilmagan bunday barcode va ScanRequired birga paydo bo‘lishi isbotlanmagan. Q20. [`_handleQuickScan` · read_only_sheet.dart:2326](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2326) · [`_receiveScannedMaterialForStart` · material_delivery.dart:249](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/material_delivery.dart#L249) · [`adminMaterialStartDeliveryCandidates` · mobile_api_material_start_receipt.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L77) · [`configure_fresh_start` · service.rs:114](../../../src/core/production_map/queue/service.rs#L114) · [`receipt_context` · raw_material_start_receipt.rs:155](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L155) · [`allows` · rezka_master.rs:62](../../../src/http/router/mobile/rezka_master.rs#L62)
