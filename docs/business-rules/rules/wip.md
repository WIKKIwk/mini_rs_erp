# WIP va kelib chiqish

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-wip) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/wip.md) · [Kirish va SQL](../trace/wip.md) · [Sinovlar](../coverage/wip.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-WIP-001

**WIP yo‘lini aniqlash** — fizik rulonni to‘g‘ri occurrence ga bog‘lash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140) · [`POST /v1/mobile/admin/production-maps/progress-qr/lookup`](../http/part-06.md#api-134) · [`PUT /v1/mobile/admin/production-maps`](../http/part-03.md#api-069)
- **Shart va natija** Order va progress beruvchi action mos. Aniq source va target stage, successor guruhi va canonical peerlar baholanadi. Eski bog‘lanmagan waiting rulon uchun yagona mos yo‘l topilishi mumkin.
- **Rad va istisno** Title yoki o‘xshash operatsiya yetmaydi. Takrorlangan uskuna, bir nechta target yoki yo‘q producer → ambiguous yoki unresolved. Pinned claimni keyingi o‘xshash apparatga almashtirish mumkin emas.
- **Ta’sir va saqlanadigan holat** Transaction manba va haqiqiy consumer ni tekshiradi. Map edit orphan yaratmasligi kerak. Bosilgan QR identity saqlanadi.
- **ERP** [`src/core/production_map/wip_route.rs:80`](../../../src/core/production_map/wip_route.rs#L80) `resolve_wip_input_route_projected` · [`src/core/production_map/wip_route.rs:192`](../../../src/core/production_map/wip_route.rs#L192) `resolve_wip_input_route_projected` · [`src/core/production_map/wip_route.rs:245`](../../../src/core/production_map/wip_route.rs#L245) `resolve_wip_input_route_projected` · [`src/core/production_map/wip_route.rs:304`](../../../src/core/production_map/wip_route.rs#L304) `validate_map_wip_routes` · [`src/core/production_map/service_parts/resolve_canonical_apparatus.rs:150`](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L150) `queue_progress_action_guard` · [`src/core/production_map/service_mutation_guard.rs:85`](../../../src/core/production_map/service_mutation_guard.rs#L85) `scoped`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:69`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69) `adminProgressQrLookup`
- **Saqlash** [`src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs:1`](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L1) `validate_wip_route_claim_tx` · [`src/db/postgres_production_map/stage_execution.rs:45`](../../../src/db/postgres_production_map/stage_execution.rs#L45) `inputs_tx`
- **Tekshiruv** **ERP** [`repeated_canonical_destination_cannot_choose_an_occurrence`:110](../../../src/core/production_map/wip_route_tests.rs#L110) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/wip.md#br-wip-001) · [Iz](../trace/wip.md#br-wip-001)
- **O‘zgarish ta’siri** [BR-MAP-002](../rules/map.md#br-map-002) Buyurtmani tahrirlash · [BR-RUN-001](../rules/run.md#br-run-001) Start · [BR-QR-001](../rules/qr.md#br-qr-001) QR lookup

## BR-WIP-002

**Opening WIP kiritish** — tayyor kirimni mapga qo‘shish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/opening-wip`](../http/part-05.md#api-098)
- **Shart va natija** Admin yoki map manage. Kalit, order va 1–500 batch. entry_apparatus birinchi, location real. Yoki source_apparatus bilan source_stage_node_id juftligi → keyingi qonuniy stage.
- **Rad va istisno** Yarim juftlik, bo‘sh ro‘yxat, berilgan fizik qiymat finite emas yoki ≤0, final source, terminal order rad. Entry rejimida boshlangan ish rad, source tarmog‘i farqli.
- **Ta’sir va saqlanadigan holat** Bir xil key va fingerprint eski intake ni qaytaradi, boshqa payload conflict. Intake va har bir batch uchun mustaqil QR. Keyingi alternativa bitta manbani ikki marta sarflamaydi.
- **ERP** [`src/http/handlers/admin/production_maps/opening_wip.rs:69`](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L69) `production_map_opening_wip` · [`src/core/production_map/service_opening_wip.rs:10`](../../../src/core/production_map/service_opening_wip.rs#L10) `create_opening_wip` · [`src/core/production_map/service_opening_wip.rs:96`](../../../src/core/production_map/service_opening_wip.rs#L96) `create_opening_wip` · [`src/core/production_map/service_opening_wip.rs:278`](../../../src/core/production_map/service_opening_wip.rs#L278) `normalize_opening_wip_input` · [`src/core/production_map/service_opening_wip.rs:360`](../../../src/core/production_map/service_opening_wip.rs#L360) `opening_wip_fingerprint`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart:14`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L14) `adminCreateOpeningWip`
- **Saqlash** [`src/db/postgres_production_map/opening_wip_helpers.rs:428`](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L428) `insert_opening_wip_batch_tx` · [`migrations/postgres/0079_opening_wip.sql:1`](../../../migrations/postgres/0079_opening_wip.sql#L1) `mini_opening_wip_intakes` · [`src/db/postgres_production_map/opening_wip_helpers.rs:227`](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L227) `create_opening_wip` · [`src/db/postgres_production_map/opening_wip_helpers.rs:433`](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L433) `insert_opening_wip_batch_tx` · [`src/db/postgres_production_map/opening_wip_helpers.rs:267`](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L267) `create_opening_wip`
- **Tekshiruv** **ERP** [`opening_wip_creates_unique_batches_and_replays_idempotently`:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/wip.md#br-wip-002) · [Iz](../trace/wip.md#br-wip-002)
- **O‘zgarish ta’siri** [BR-WIP-003](../rules/wip.md#br-wip-003) Opening kirimini topish · [BR-WIP-004](../rules/wip.md#br-wip-004) Opening WIP bekor qilish · [BR-RUN-001](../rules/run.md#br-run-001) Start · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) Resursni tiklash

## BR-WIP-003

**Opening kirimini topish** — boshlang‘ich va oddiy WIPni aralashtirmaslik. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/opening-wip`](../http/part-05.md#api-097) · [`POST /v1/mobile/admin/production-maps/opening-wip/lookup`](../http/part-05.md#api-099) · [`POST /v1/mobile/admin/production-maps/opening-wip/qr/report`](../http/part-05.md#api-101) · [`POST /v1/mobile/admin/production-maps/opening-wip/print`](../http/part-05.md#api-100)
- **Shart va natija** GET queue read, lookup queue manage yoki boshqaruvchi. Assigned va mos order bilan tasdiqlangan kirim izlanadi. QR va batch bo‘sh bo‘lsa nomzod tarmog‘i bor.
- **Rad va istisno** Begona apparat, noto‘g‘ri QR, boshqa bosqich yoki strict navbat cheklovi amal qiladi. Master scope ro‘yxatida opening GET bor, lookup POST yo‘q. Print admin yoki map manage.
- **Ta’sir va saqlanadigan holat** Lookup va report claim qilmaydi. Startda tanlangan manba band qilinadi, ikkinchisi qoladi. Reprint alohida HTTP yo‘li.
- **ERP** [`src/http/handlers/admin/production_maps/opening_wip.rs:161`](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L161) `production_map_opening_wip_print` · [`src/http/handlers/admin/production_maps/opening_wip.rs:247`](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L247) `production_map_opening_wip_lookup` · [`src/http/handlers/admin/production_maps/opening_wip.rs:282`](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L282) `production_map_opening_wip_lookup` · [`src/http/handlers/admin/production_maps/opening_wip.rs:368`](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L368) `production_map_opening_wip_qr_report` · [`src/http/router/mobile/rezka_master.rs:28`](../../../src/http/router/mobile/rezka_master.rs#L28) `allows` · [`src/core/production_map/service_opening_wip.rs:245`](../../../src/core/production_map/service_opening_wip.rs#L245) `opening_wip_target_stage` · [`src/http/router/mobile/rezka_master.rs:96`](../../../src/http/router/mobile/rezka_master.rs#L96) `allows`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart:184`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L184) `adminLookupOpeningWip`
- **Saqlash** [`src/db/postgres_production_map/opening_wip_helpers.rs:153`](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L153) `load_opening_wip_batch_tx`
- **Tekshiruv** **ERP** [`opening_wip_worker_lookup_is_qr_exact_and_apparatus_scoped`:149](../../../src/http/admin_route_tests/opening_wip.rs#L149) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/wip.md#br-wip-003) · [Iz](../trace/wip.md#br-wip-003)
- **O‘zgarish ta’siri** [BR-QR-001](../rules/qr.md#br-qr-001) QR lookup · [BR-ACCESS-004](../rules/access.md#br-access-004) Rezka ish maydoni · [BR-RUN-001](../rules/run.md#br-run-001) Start

## BR-WIP-004

**Opening WIP bekor qilish** — ishlatilgan kirimni saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`DELETE /v1/mobile/admin/production-maps/opening-wip`](../http/part-04.md#api-096)
- **Shart va natija** Admin yoki ruxsatli brigader ishlatilmagan rulonni sabab va tasdiq bilan bekor qiladi. Server `batch_id`, `order_id` va `qr_payload` bir rulonga tegishli ekanini tekshiradi. Oxirgi rulon bekor qilinsa, kirim ham bekor bo‘ladi.
- **Rad va istisno** Begona rol, ishlatilgan rulon, bo‘sh sabab, tasdiqsiz so‘rov yoki mos kelmagan identifikatorlar holatni o‘zgartirmaydi.
- **Saqlash** [0274](../../../migrations/postgres/0274_opening_wip_cancel_audit.sql) orqali `mini_opening_wip_cancel_audit` yozuvi rulon bilan bitta tranzaksiyada saqlanadi. Takroriy so‘rov birinchi yozuvni o‘zgartirmaydi. Tarix faqat `admin.access` huquqli adminga ochiq.
- **ERP** [HTTP](../../../src/http/handlers/admin/production_maps/opening_wip.rs) · [amal](../../../src/core/production_map/service_opening_wip.rs) · [tranzaksiya](../../../src/db/postgres_production_map/opening_wip_helpers.rs)
- **V2** [tasdiq va tarix](../../../../accord_mobile_v2/lib/src/features/production/presentation/opening_wip/cancellation_audit.dart) · [so‘rov](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip.dart)
- **Tekshiruv** **ERP** [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake`:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/wip.md#br-wip-004) · [Iz](../trace/wip.md#br-wip-004)
- **O‘zgarish ta’siri** [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) Bitta rulonni qaytarish · [BR-WIP-002](../rules/wip.md#br-wip-002) Opening WIP kiritish

## BR-WIP-005

**WIP ro‘yxati** — ishlab chiqargan apparat tarixini chegaralash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/wip-batches`](../http/part-07.md#api-161)
- **Shart va natija** Map read/manage yoki queue read. Cheklangan actor uchun current yoki next assigned, aks holda order scope. Producer rejimi order va producer_apparatus, status all talab qiladi.
- **Rad va istisno** Producer bilan apparat, next yoki location filtri aralashmaydi. own_worker va before_batch_id oddiy rejimda rad. own_worker bo‘sh ref bilan rad.
- **Ta’sir va saqlanadigan holat** Ishlab chiqaruvchi bo‘yicha filtrlash va paging birgalikda eski erkin rulonni topishi kerak. Tarix ko‘rinishi sarflashga ruxsat bermaydi.
- **ERP** [`src/http/handlers/admin/production_maps/wip.rs:93`](../../../src/http/handlers/admin/production_maps/wip.rs#L93) `production_map_wip_batches` · [`src/http/handlers/admin/production_maps/wip.rs:132`](../../../src/http/handlers/admin/production_maps/wip.rs#L132) `production_map_wip_batches` · [`src/http/handlers/admin/production_maps/wip.rs:176`](../../../src/http/handlers/admin/production_maps/wip.rs#L176) `production_map_wip_batches`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:84`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L84) `adminWipBatches`
- **Saqlash** [`migrations/postgres/0001_mini_erp_foundation.sql:374`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) `mini_progress_batches`
- **Tekshiruv** **ERP** [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output`:116](../../../tests/wip_producer_history.rs#L116) · o‘tdi [E05](../test-runs.md#e05). [Testlar va yetishmagan ssenariy](../coverage/wip.md#br-wip-005) · [Iz](../trace/wip.md#br-wip-005)
- **O‘zgarish ta’siri** [BR-HISTORY-001](../rules/history.md#br-history-001) Kunlik ish tarixi · [BR-QR-002](../rules/qr.md#br-qr-002) QR pasporti · [BR-PADDON-004](../rules/paddon.md#br-paddon-004) WIP qo‘shish va yechish · [BR-HISTORY-012](../rules/history.md#br-history-012) Bajarilgan ishlar va yopilgan orderlarni o‘qish

## BR-WIP-006

**Qatlam qoldig‘ini qaytarish** — asl kirim va qoldiqni ikki marta hisoblamaslik. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/layer-remainders`](../http/part-04.md#api-090) · [`POST /v1/mobile/admin/production-maps/layer-remainders`](../http/part-04.md#api-091) · [`POST /v1/mobile/admin/production-maps/layer-remainders/reprint`](../http/part-04.md#api-092)
- **Shart va natija** Laminatsiya doirasi va apparatga ruxsat. progress_batch, opening yoki raw material manbasi. Mos session va expected_revision → qoldiq yozuvi. Alohida POST uchun AdminAccess, ProductionMapManage yoki ApparatusQueueManage, apparat doirasi, bo‘sh bo‘lmagan actor ref, musbat remaining_net_kg va 8–128 bayt request_id kerak.
- **Rad va istisno** Frozen, eski revision yoki avval qaytarilgan source rad. Alohida yozishda active session rad, raw_material uchun Completed kerak. Smena hisoboti ichidagi nol qoldiq alohida yo‘l. print_count >1 rad.
- **Ta’sir va saqlanadigan holat** Asl manba va child lineage saqlanadi. Waiting qoldiq stage yopilishini ushlab turadi. Oddiy QR correction bloklanadi, reprint yangi qoldiq yaratmaydi. Xotira sinovida ikkala navbat avval completed qilib qo‘yilgan. order_status_detail da ProductionCompleted turib ham qoldiq uchun hisoblangan laminatsiya control Pending va Start beradi. Saqlangan lifecycle va amaldagi bosqich nazoratini alohida o‘qing.
- **ERP** [`src/http/handlers/admin/production_maps/layer_remainders.rs:139`](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L139) `production_map_layer_remainder_reprint` · [`src/http/handlers/admin/production_maps/layer_remainders.rs:186`](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L186) `validate_layer_print` · [`src/core/production_map/layer_remainder.rs:411`](../../../src/core/production_map/layer_remainder.rs#L411) `record_layer_remainder` · [`src/http/handlers/admin/production_maps/layer_remainders.rs:150`](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L150) `layer_remainder_principal` · [`src/http/handlers/admin/production_maps/layer_remainders.rs:172`](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L172) `layer_remainder_scope`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart:531`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L531) `_layerRemainderPost`
- **Saqlash** [`src/db/postgres_production_map/layer_remainder_parts/raw_event.rs:84`](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L84) `record_layer_remainder_tx` · [`src/db/postgres_production_map/layer_remainder_parts/raw_event.rs:205`](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L205) `record_layer_remainder_tx` · [`src/db/postgres_production_map/layer_remainder.rs:386`](../../../src/db/postgres_production_map/layer_remainder.rs#L386) `record_layer_remainder` · [`src/db/postgres_production_map/layer_remainder.rs:395`](../../../src/db/postgres_production_map/layer_remainder.rs#L395) `record_layer_remainder` · [`src/db/postgres_production_map/layer_remainder.rs:416`](../../../src/db/postgres_production_map/layer_remainder.rs#L416) `record_layer_remainder` · [`src/db/postgres_production_map/layer_remainder_parts/raw_event.rs:94`](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L94) `record_layer_remainder_tx` · [`src/db/postgres_production_map/layer_remainder_parts/raw_event.rs:107`](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L107) `record_layer_remainder_tx` · [`src/db/postgres_production_map/layer_remainder.rs:404`](../../../src/db/postgres_production_map/layer_remainder.rs#L404) `record_layer_remainder`
- **Tekshiruv** **ERP** [`remainder_keeps_lamination_open_without_counting_another_printed_roll`:148](../../../tests/layer_remainder_wip.rs#L148) · o‘tdi [E01](../test-runs.md#e01). [Testlar va yetishmagan ssenariy](../coverage/wip.md#br-wip-006) · [Iz](../trace/wip.md#br-wip-006)
- **O‘zgarish ta’siri** [BR-CALC-001](../rules/calc.md#br-calc-001) Rulon netto va qoldiq · [BR-CLOSE-003](../rules/close.md#br-close-003) Reopen manbalarini ajratish · [BR-QR-003](../rules/qr.md#br-qr-003) Rulon qiymatini tuzatish
