# Amaldagi 13 ta tafovut

[Indeks](INDEX.md) · [Bajarish qaydi](test-runs.md) · [Savollar](open-questions.md) · [Xavflar](risks.md) · [Qamrov](TESTS.md)

C-01…03 ikki martadan kuzatilgan test va kod farqlari. C-04…06 bir-biriga mos kelmaydigan kirish shartlari. C-07 va C-10 V2 sinov rejimi chegaralari. C-08 bir maqsaddagi ikkita HTTP yo‘lining turli himoyasi. C-09 ulanish konfiguratsiyasi, C-11 rol nomlari talqini. C-12 da qaytarishni qo‘llovchi belgi bilan uni saqlash sharti farq qiladi. C-13 da taglikdagi rulonni uzish bir necha kirish yo‘lida turlicha. Bularning har biri bitta kartada CONFLICT. Ko‘p havola bir qarama-qarshilikni ko‘paytirmaydi. Farqning o‘zi qaysi qatlamni o‘zgartirish kerakligini belgilamaydi.

## C-01

**Navbat nazoratining etalon qiymati** · [BR-QUEUE-001](rules/queue.md#br-queue-001) · [E01](test-runs.md#e01) · [E02](test-runs.md#e02)

- [`complete_queue_controls_and_store_reads_match_original_library`:305](../../tests/queue_opening_projection.rs#L305) birinchi `maps-1-records-0` misolida [`assert_eq!`:309](../../tests/queue_opening_projection.rs#L309) da to‘xtadi. Bir oqimda ham takrorlandi.
- [Etalon](../../tests/support/queue_projection_baseline.json#L6) `bed0537e089075013bc4cda2d0d95c951a44d712f3a1ed57dd9d9f2f89d02690`. Amalda `2915a8ed72101ca8f341b2c241f609f40d98efb150e9fea0160e5e33c4059c7d`.
- [`run_case`:297](../../tests/queue_opening_projection.rs#L297) ichida `controls` va `calls` birga hisoblanadi. Avval fixture o‘zgarmagani tekshiriladi. Qaysi nazorat qiymati yoki store murojaati o‘zgargani UNKNOWN. Faqat digest asosida Start noto‘g‘ri ochilgan deb bo‘lmaydi.
- **Given** bitta xarita va 0 ta yozuvli bir xil sinov ma’lumoti. **When** eski va joriy natijada controls va calls mustaqil solishtiriladi. **Then** birinchi farq alohida ko‘rinadi, saqlangan ma’lumot o‘zgarmaydi. Etalon qayta yozilmadi.

## C-02

**Kadr soni tekshiruvidan avval katalog xatosi** · [BR-MAP-006](rules/map.md#br-map-006) · [BR-PLAN-008](rules/plan.md#br-plan-008) · [E09](test-runs.md#e09) · [E10](test-runs.md#e10)

- [`explicit_cut_plan_mismatch_has_node_details_and_no_writes`:125](../../tests/template_plan_contract.rs#L125) `PUT` orqali 4 ta rejalangan va 5 ta talab qilingan kadr yuboradi. [`assert_eq!`:143](../../tests/template_plan_contract.rs#L143) 400 va `rezka_frame_groups_invalid` kutadi. `cut` tafsilotlari, xarita va andoza o‘zgarmaganini keyingi assertionlar tekshirishi kerak.
- Ikkala bajarishda 500 va `order product catalog lookup failed`. [`refresh_reused_order_product`:173](../../src/http/handlers/admin/production_maps_save_helpers.rs#L173) ichidagi mahsulotni qayta tekshirish yo‘li. Dastlabki assertiondan keyingilari ishlamadi. Haqiqiy baza yoki noto‘g‘ri kadr yozuvi haqida xulosa yo‘q.
- **Given** mos katalog mahsuloti bilan va katalog javobi yo‘q ikkita mustaqil misol. **When** bir xil noto‘g‘ri reja yuboriladi. **Then** status, xato tafsiloti, mavjud xarita, yangi order va andozalar soni har ikkala holatda ham olinadi. Qaysi xato ustun bo‘lishi kerakligi ochiq.

## C-03

**Kesuvchi uchun boshqa apparat tafsiloti** · [BR-SYNC-002](rules/sync.md#br-sync-002) · [BR-MACHINE-001](rules/machine.md#br-machine-001) · [E14](test-runs.md#e14) · [E15](test-runs.md#e15)

- [`worker_show_all_apparatus_tabs`:294](../../tests/worker_queue_window/worker_list.rs#L294) true qilingach [`assert_eq!`:301](../../tests/worker_queue_window/worker_list.rs#L301) OTHER apparatidagi `zakaz-unrelated` uchun 200 kutadi. Ikkala bajarishda 403.
- [`show_all_worker_apparatus`:160](../../src/app.rs#L160) master uchun umumiy ko‘rishni o‘chiradi. [`show_all_worker_apparatus`:172](../../src/app.rs#L172) apparatchining kesish apparatiga aniq tayinlovini ham hisobga oladi. [`read_detail`:260](../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L260) da faqat sozlamaning o‘zi yetmaydi.
- **Given** bir xil global flag va ikki ishchi, bittasida CUT, boshqasida faqat bosma. **When** har biri boshqa faol apparatning ko‘rinadigan orderini o‘qiydi. **Then** kesuvchi uchun amaldagi 403, boshqasida shu apparatga tegishlilik va ko‘rinish tekshiriladi. Birinchi holatda begona map yo‘q. Kutilma biznes egasiga qoldirildi.

## C-04

**Tayyorlov ishchisining kunlik chiqindisi** · [BR-WASTE-001](rules/waste.md#br-waste-001) · [BR-ACCESS-005](rules/access.md#br-access-005) · [BR-CUT-011](rules/cut.md#br-cut-011)

- [`allows`:32](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L32) sahifani ochadi. [`workerDailyWaste`:22](../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22) V2 da sun’iy javob bilan. [`daily`:273](../../src/http/handlers/waste.rs#L273) faol tayyorlov ishchisining metr hisobini ajratadi.
- [`enforce_scope`:29](../../src/http/router/mobile/brigader.rs#L29) → [`allows_preparation_cutting`:54](../../src/http/router/mobile/brigader.rs#L54) da `GET /v1/mobile/waste/daily` yo‘q. Oddiy haqiqiy bearer sessiyasida handlergacha 403. [`FORBIDDEN`:702](../../src/http/admin_route_tests/preparation_orders.rs#L702) ham shuni kutadi. PostgreSQL misoli bajarilmadi.
- [Juft sinov](coverage/waste.md#br-waste-001) uchun umumiy waste va maxsus cutting daily alohida olinadi. Hisobot birligi kg va metr aralashtirilmaydi.

## C-05

**Rezka masteri uchun chiqindi qutilari** · [BR-WASTE-002](rules/waste.md#br-waste-002) · [BR-ACCESS-004](rules/access.md#br-access-004)

- [`operator_capability`:234](../../src/http/handlers/waste.rs#L234) master va aparatchi uchun o‘qish yoki boshqarish huquqini ajratadi. [`operator_scope`:202](../../src/http/handlers/waste.rs#L202) uskuna doirasini qayta tekshiradi.
- [`allows`:28](../../src/http/router/mobile/rezka_master.rs#L28) va [`allows`:77](../../src/http/router/mobile/rezka_master.rs#L77) quti URLlarini o‘tkazmaydi. Faol kesish uskunasi va queue grantlari bo‘lsa ham oddiy master so‘rovi 403 bilan qaytadi. Bu statik tahlil, qurilmada o‘lchanmadi.
- [Sinov](coverage/waste.md#br-waste-002) da ayni uskuna uchun tayinlangan aparatchi bilan solishtiriladi. V2 dagi [`wasteBinDetail`:285](../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L285) uskunani uzatmaydi. Bu alohida detal chaqiruvi haqiqatan operator ekranidan ishlatilishi UNKNOWN.

## C-06

**Tayyorlov ishchisining jonli kanali uchun ticket** · [BR-SYNC-003](rules/sync.md#br-sync-003) · [BR-CUT-004](rules/cut.md#br-cut-004)

- [`_PreparationCuttingWorkScreenState`:67](../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L67) → [`start`:41](../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_live.dart#L41) → [`preparationCuttingLive`:62](../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L62) → [`_productionMapDecodedLive`:32](../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L32) → [`connectPrivateLive`:64](../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L64). Yangi ulanishga `POST /v1/mobile/auth/live-ticket` kerak.
- [`enforce_scope`:29](../../src/http/router/mobile/brigader.rs#L29) va [`allows_preparation_cutting`:64](../../src/http/router/mobile/brigader.rs#L64) bu POSTni tayyorlov ishchisiga ochmaydi. [`role_allows`:80](../../src/http/router/mobile/live_auth.rs#L80) dagi rol tekshiruviga yetishdan avval oddiy bearer so‘rovi 403 bilan tugashi mumkin. Bevosita upgrade yo‘lida [`LiveSession`:21](../../src/http/router/mobile/brigader.rs#L21) mavjud, [`cutting_live`:167](../../src/http/handlers/preparation/cutting_work.rs#L167) o‘z shartlarini qo‘llaydi.
- **Given** jamoaga tayinlangan faol tayyorlov ishchisi. **When** bichim oynasi xususiy oqimga ulanadi. **Then** ticket statusi va upgrade alohida qayd etiladi. 403 dan so‘ng V2 ning qayta o‘qish va qayta ulanish tarmoqlari tekshiriladi. Oddiy GET javobi oqim ishlayotganini isbotlamaydi. Jonli ulanish qilinmadi.

## C-07

**Rezka astatka takrorida o‘zgargan tarkib** · [BR-REZKA-006](rules/rezka.md#br-rezka-006)

- [`commit_rezka_report`:290](../../src/db/postgres_production_map/stage_execution.rs#L290) actor roli, ref va `request_id` bo‘yicha o‘qiydi. [`commit_rezka_report`:299](../../src/db/postgres_production_map/stage_execution.rs#L299) oldingi JSON farq qilsa `ProgressInputInvalid` qaytaradi.
- [`adminRezkaAstatkaReport`:118](../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L118) TestMode da avvalgi report identifikatori bilan natijani qaytaradi. [`adminRezkaAstatkaReport`:170](../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L170) odatiy rejimda HTTP ga o‘tadi.
- [Juft sinov](coverage/rezka.md#br-rezka-006) uchun ikkala qiymat ham mustaqil ravishda yaroqli bo‘lsin. Birinchi javob yo‘qolgach o‘zgargan qiymatga muvaffaqiyat ko‘rsatilishi mumkin. ERP qayta yozdi degan xulosa chiqmaydi.

## C-08

**Bitta WIPni omborga qabul qilishning ikki yo‘li** · [BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011)

Ikkisiga ham aynan `werka`, `WerkaAccess` va tegishli ombor kerak. Eski URL dagi `admin` so‘zi admin rolini anglatmaydi.

| Shart | Universal QR | Oldingi finished-goods yo‘li |
|---|---|---|
| Oldindan o‘qish va so‘rov | [`werka_qr_preview`:70](../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L70) → [`werka_wip_receive`:153](../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L153). Previewdan `snapshot_token` keladi. | [`production_map_finished_goods_receive`:358](../../src/http/handlers/admin/production_maps/wip.rs#L358) → [`receive_finished_goods`:187](../../src/core/production_map/wip/service.rs#L187). Batch ID yoki QR, ombor, actor. Token service ga uzatilmaydi. |
| A’zolik va yangilik | [`receive_blocked_reason`:74](../../src/core/production_map/wip/warehouse.rs#L74) va [`commit`:124](../../src/db/postgres_production_map/warehouse_wip.rs#L124) kutilgan snapshot va qabulga to‘siqni qulf ichida ham tekshiradi. | [`receive_finished_goods`:224](../../src/core/production_map/wip/service.rs#L224) mahsulot va yakuniy Waiting talab qiladi. [`store_finished_goods_batch_tx`:13](../../src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs#L13) yozishdan oldin band batchning holatini tekshiradi. Bu oqimda ayni paddon a’zoligini qayta tekshirish aniqlanmadi. |
| Takror | Mos oldingi tasdiq va ombor uchun saqlangan receipt olish tarmog‘i bor. | Qabul qilingan batch Waiting emas. Universal token bilan qaytarish shartnomasi aniqlanmadi. |

[Bir xil boshlang‘ich holatli sinov](coverage/paddon.md#br-paddon-011) bilan muhr, receipt, stock va membership birga o‘qilishi kerak. Eski yo‘lga V2 dagi bevosita chaqiruv topilmadi. Statik farq qayd etildi. Ishchi bazada yaxlitlik buzilgani kuzatilmagan, bu so‘rovlar bajarilmadi.

## C-09

**Eski Rezka split va ishchi konfiguratsiya** · [BR-SPLIT-007](rules/split.md#br-split-007) · [BR-SPLIT-002](rules/split.md#br-split-002)

- [`_submit`:397](../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L397) → [`rezkaSplit`:31](../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L31) da mijozning `/rezka/split` so‘rovi bor. [`split_keeps_scrap_in_repack_without_printing_qr`:83](../../src/core/rezka/service_tests.rs#L83) va [`rezka_split_creates_repack_and_prints_output_qrs`:47](../../src/http/rezka_route_tests.rs#L47) test do‘koni berilgan yo‘llarni tekshiradi.
- [`build_rezka_service`:29](../../src/app_parts/build_admin_service.rs#L29) drayver va EPC manbasini ulaydi. [`split`:58](../../src/core/rezka/service/flow.rs#L58) da saqlash vositasi kerak. [`repack_store_configured_for_test`:236](../../src/app_tests.rs#L236) false bo‘lishi [E24](test-runs.md#e24) da tekshirildi.
- Faqat ruxsat, validatsiya va oldingi qidiruvdan o‘tilgan holatda `NotConfigured` → [`503`:216](../../src/http/handlers/rezka.rs#L216). Barcha so‘rovga 503 deb umumlashtirmang. [To‘liq HTTP tekshiruvi](coverage/split.md#br-split-007) ochiq. Alohida `raw-material-split` yo‘li uchun bu xulosa qo‘llanmaydi.

## C-10

**Buyurtmani o‘chirishda navbatning birinchi o‘rni** · [BR-MAP-017](rules/map.md#br-map-017) · [BR-QUEUE-002](rules/queue.md#br-queue-002)

- [`delete_order`:389](../../src/core/production_map/order_control/service.rs#L389) faqat boshlang‘ich apparatlarni, muqobillari bilan, tekshiradi. Boshqa bloklovchilar alohida hisoblanadi.
- [`_applyTestModeOrderControl`:102](../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_helpers_part_01.dart#L102) → [`_testModeVisibleOrderIdsByApparatus`:178](../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_queue_runtime_helpers_part_02.dart#L178) TestMode da barcha ko‘rinadigan apparatlar bo‘yicha birinchi o‘rinni tekshiradi. A → B da faqat B boshida bo‘lgan, hali boshlanmagan orderda demo ortiqcha to‘siq ko‘rsatishi mumkin.
- [Alohida ikki nusxadagi misol](coverage/map.md#br-map-017) uchun oldindan material, sinov, ochilish WIP va eski ish tarixi yo‘qligi ham tekshiriladi. Real yozuv o‘chirilmadi.

## C-11

**Tayyorlov masteri nomining bandligi** · [BR-ACCESS-007](rules/access.md#br-access-007) · [BR-ACCESS-008](rules/access.md#br-access-008)

- [`system_role_definitions`:38](../../src/core/authz/queries.rs#L38) tizim roli sifatida `tayyorlov_masteri` ni beradi. [`system_role_ids`:126](../../src/core/authz/normalize.rs#L126) rezerv ID larida u yo‘q. [`normalize_custom_role`:12](../../src/core/authz/normalize.rs#L12) dan qolgan talablarga mos maxsus rol o‘tishi mumkin.
- [`upsert_role_definition`:49](../../src/core/admin/service/roles.rs#L49) saqlagan ta’rifni qaytaradi. [`all_role_definitions`:21](../../src/core/admin/service/roles.rs#L21) barcha ta’riflarni o‘qiganda tizim bilan to‘qnashgan custom ID ni tashlaydi. Bir xil kalit yozish va o‘qishda turlicha talqin qilinadi.
- [Ajratilgan store misoli](coverage/access.md#br-access-007) da PUT, GET va assignmentga tushgan haqiqiy capabilitylar alohida tekshirilishi kerak. Bu tahlil ruxsat oshirilganini ko‘rsatmaydi.

## C-12

**Rezka masteri boshlagan ishni qaytarish dalili** · [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [Q-19](open-questions.md#q-19)

- [`cancel-start`:118](../../src/http/router/mobile/rezka_master.rs#L118) va [`scanned-wips/return`:121](../../src/http/router/mobile/rezka_master.rs#L121) master filtridan o‘tadi. [`principal_role_code`:48](../../src/http/handlers/admin/production_maps/helpers_parts/ambiguous_raw_material_apparatuses.rs#L48) va [`build_started_progress`:78](../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) rolni `rezka_master` sifatida qoldiradi. [`prepare_apparatus_queue_action_with_progress`:466](../../src/core/production_map/queue/execution.rs#L466) oldingi bosqich kerak bo‘lgan Start uchun `cancel_start_supported=true` qo‘yadi. [`control`:32](../../src/core/production_map/cancel_start.rs#L32) ikkala operator rolini taniydi.
- [`apply_queue_progress_tx`:186](../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) dagi [`before_start_tx`:137](../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L137) faqat `aparatchi` sessiyasiga nazorat nuqtasi tayyorlaydi. [`after_start_tx`:252](../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L252) da usiz qaytiladi. [`snapshot_order_action_control`:395](../../src/core/production_map/queue/service_parts/snapshot_order_action_control.rs#L395) dagi `cancel_start` va [`_workerCancelStartControl`:23](../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L23) dagi tugma haqiqiy nazorat nuqtasiga bog‘liq. Demak, qolgan barcha shartlar bir xil bo‘lsa ham master o‘zi boshlagan odatiy yangi Rezka ishida bu yo‘l uchun token olmaydi.
- Shu farq [`before_claim_tx`:66](../../src/db/postgres_production_map/scanned_wip.rs#L66) da ham bor. Master olgan kirim uchun odatiy yangi claim yozilmaydi. [`history_tx`:174](../../src/db/postgres_production_map/scanned_wip.rs#L174) bo‘yicha tarixda sessiya linki asosida satr ko‘rinishi mumkin. Oldingi holat nusxasi bo‘lmasa [`project`:440](../../src/db/postgres_production_map/scanned_wip.rs#L440) qaytarish tokenini bermaydi. Eski yoki boshqa operator oldin yaratgan dalilni alohida tekshirish kerak. [BR-CANCEL-004](rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](rules/cancel.md#br-cancel-006)
- [`all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely`:232](../../tests/cancel_start.rs#L232) nomidagi `all_wip_operators` turli apparatlarni aylanadi. [`actor`:32](../../tests/cancel_start.rs#L32) doim `aparatchi`. PostgreSQL sinovi bajarilmagan. Bu kod tarmoqlari orasidagi tafovut. Real qurilma yoki ishchi bazada xato qayd etilmadi. [Taqqoslash misollari](cross-role.md#juftliklar-uchun-qoshimcha-qabul-misollari).

## C-13

**Taglikdagi materialni orderdan uzish** · [BR-MATERIAL-011](rules/material.md#br-material-011) · [Q-20](open-questions.md#q-20)

- [`raw_material_unlink_stock_guard`:320](../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L320) da `on_paddon` mumkin. [`delete_raw_material_assignment`:265](../../src/db/postgres_production_map/materials/rules.rs#L265) ham uni qabul qiladi. [`delete_raw_material_assignment`:286](../../src/db/postgres_production_map/materials/rules.rs#L286) da mos orderning bandligini yechish uchun alohida tarmoq bor. Handler bo‘sh statusni ham o‘tkazadi. PG da stock satri bor bo‘lsa bo‘sh satr tekshiruvdan o‘tmaydi.
- [`scannedRawMaterialCanBeUnlinked`:40](../../../accord_mobile_v2/lib/src/features/raw_materials/logic/assignment_status.dart#L40) skanda, [`build`:82](../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/manual_assignment_sheets.dart#L82) qo‘lda tanlashda va [`_rawMaterialAssignmentIsLocked`:68](../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L68) order oynasida `on_paddon` ni bloklaydi. [`TestMode`:132](../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L132) ham rad qiladi.
- [`measureText`:415](../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L415) bog‘lanish kelsa tugmani `_saving` bo‘yicha boshqaradi. [`_unlinkSelectedRawMaterials`:203](../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L203) tanlangan bog‘lanishlar uchun alohida so‘rov yuboradi. Ularning yuqori darajadagi filtridan ayni rulon o‘tishi amalda sinalmadi.
- [`raw_material_assignment_can_be_unlinked_before_start`:4](../../src/http/admin_route_tests/raw_materials/unlink.rs#L4) va [`raw_material_assignment_unlink_rejects_started_stock`:115](../../src/http/admin_route_tests/raw_materials/unlink.rs#L115) boshlashdan oldin va keyin keladigan javobni qoplaydi. [Taglik holati](coverage/material.md#br-material-011) ochiq. [`raw material assignment unlink explains in-use stock and order`:2196](../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2196) va [`raw material assignment unlink explains consumed stock and order`:2233](../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2233) V2 da band va sarflangan material xabarini tekshiradi.

## Hujjat, eski yo‘l va sinov nomlarini ajratish

Quyidagi kuzatuvlar qo‘shimcha CONFLICT kartalari sifatida sanalmadi. Ular hujjatning qaysi chegarada qo‘llanishini yoki sinov nomidan qanday xulosa chiqmasligini tushuntiradi.

| Manba | Chegara va holat |
|---|---|
| [Cancel Start](../cancel-start.md#L21) | “Route edits” umumiy taqiq sifatida yozilgan. [BR-CANCEL-002](rules/cancel.md#br-cancel-002) da tekshirilgan selective overlay istisnosi bor. Istalgan marshrut o‘zgarishi doim rad bo‘ladi degan talqin eskirgan. |
| [Output statistikasi](../production-output-stats.md#L25) | Dokumentda uchta asosiy grant tilga olingan. [`production_map_output_stats`:18](../../src/http/handlers/admin/production_maps/output_stats.rs#L18) da `ProductionMapRead` ham bor. [`production_map_output_stats`:27](../../src/http/handlers/admin/production_maps/output_stats.rs#L27) baribir barcha apparatni ko‘rish uchun alohida shart qo‘yadi. [BR-HISTORY-002](rules/history.md#br-history-002). |
| [Re-pause](../resume-re-pause.md#L14) | “Boshqa ishchi” iborasi barcha rollarga tatbiq etilmaydi. [`attach_checkpoint`:51](../../src/core/production_map/re_pause.rs#L51) ikkala uchini tekshiradi. Joriy xodimni saqlash hujjatga mos. [BR-PAUSE-005](rules/pause.md#br-pause-005) · [BR-PAUSE-006](rules/pause.md#br-pause-006). |
| [Vaqtinchalik pauza](../temporary-order-pause.md#L20) | Pauzadagi kartani surish mumkin. Bu band materialni bo‘shatish huquqi bermaydi. [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-004](rules/pause.md#br-pause-004) · [BR-QUEUE-004](rules/queue.md#br-queue-004). |
| [Ombor QR](../warehouse-qr-preview.md#L28) | Snapshot, a’zolik va retry tavsifi ikkita maxsus werka yo‘liga tegishli. Uni barcha ombor kirimlariga yoyish DOCUMENTED darajasida ham ko‘rsatilmagan. [Farq](#c-08). |
| [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it`:6](../../src/http/admin_route_tests/paddon_management.rs#L6) va [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon`:154](../../src/http/admin_route_tests/paddon_qr_print.rs#L154) | Sinov nomidagi “only admin” va “every authenticated role” barcha 16 rol kombinatsiyasini qamramaydi. Boshqaruv, birinchi chop va qayta chopni alohida tekshiring. [BR-PADDON-002](rules/paddon.md#br-paddon-002) · [BR-PADDON-006](rules/paddon.md#br-paddon-006). |
| [`stage_participants_is_admin_only_and_scoped_to_the_order_stage`:10](../../src/http/admin_route_tests/order_pages.rs#L10) | Testdagi admin va oddiy ishchi juftligi brigaderning holatini yopmaydi. [`require_capability`:52](../../src/http/handlers/admin/system/auth.rs#L52) admin ish maydoniga kirish bilan birga router doirasini ham hisobga olishni talab qiladi. [BR-ACCESS-003](rules/access.md#br-access-003) · [BR-SYNC-010](rules/sync.md#br-sync-010). |

## Sinov infratuzilmasi

[E07](test-runs.md#e07) va [E12](test-runs.md#e12) da beshta Rust integratsiya targetidagi yettita `FormulaLine` konstruktorida `additive` berilmagan. E0063 kompilyatsiya xatosi bilan to‘xtadi. [E18](test-runs.md#e18) da mahalliy SQLite ochilmadi, ajratilgan [E19](test-runs.md#e19) o‘tdi. Sabab UNKNOWN. Bu hodisalar biznes qarorlaridagi 13 tafovutga qo‘shilmadi. [Manba satrlari](test-runs.md#kutilganidan-farq-qilgan-natijalar).
