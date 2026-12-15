# Miqdor va hisob

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-calc) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/calc.md) · [Kirish va SQL](../trace/calc.md) · [Sinovlar](../coverage/calc.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-CALC-001

**Rulon netto va qoldiq** — aniq nolni yo‘q qiymatdan ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/output-stats`](../http/part-05.md#api-112) · [`POST /v1/mobile/admin/production-maps/layer-remainders`](../http/part-04.md#api-091)
- **Shart va natija** Rulon gross_qty yo‘q bo‘lsa finished_goods_kg. Gross musbat, tara 0…gross → net = gross − tara. Saqlangan include_bobina_in_net true → gross. Output SQL da correction ustun.
- **Rad va istisno** Gross 0 yoki noma’lum, tara ortiqcha yoki noma’lum bo‘lsa oddiy net null. Teng tara → aniq 0. 10¹² va katta yaroqsiz. Qoldiq > net yoki ≤0 rad.
- **Ta’sir va saqlanadigan holat** Milliondan bir birlikda hisob. Qoldiq metri yaqin butun birlikka (meter × remaining + net/2) / net. Statistika bitta qiymat yetishmasa ham known_value va missing_count ni ajratadi.
- **ERP** [`src/core/production_map/catalog/definition.rs:78`](../../../src/core/production_map/catalog/definition.rs#L78) `includes_bobina_in_output_net` · [`src/core/production_map/layer_remainder.rs:248`](../../../src/core/production_map/layer_remainder.rs#L248) `layer_remainder_meter`
- **V2** [`lib/src/features/shared/logic/wip_weights.dart:23`](../../../../accord_mobile_v2/lib/src/features/shared/logic/wip_weights.dart#L23) `_weightUnits`
- **Saqlash** [`src/db/postgres_production_map/output_stats.sql:40`](../../../src/db/postgres_production_map/output_stats.sql#L40) `correction_values` · [`src/db/postgres_production_map/output_stats.sql:93`](../../../src/db/postgres_production_map/output_stats.sql#L93) `aggregated`
- **Tekshiruv** **ERP** [`invalid_weights_and_core_larger_than_gross_are_unknown`:215](../../../src/core/production_map/paddon/weights.rs#L215) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-001) · [Iz](../trace/calc.md#br-calc-001)
- **O‘zgarish ta’siri** [BR-HISTORY-002](../rules/history.md#br-history-002) Output statistikasi · [BR-WIP-006](../rules/wip.md#br-wip-006) Qatlam qoldig‘ini qaytarish · [BR-MACHINE-003](../rules/machine.md#br-machine-003) Rezka parametrlarini saqlash

## BR-CALC-002

**Buyurtma metrajini hisoblash** — chiqindi ulushini ishlab chiqarish hajmiga qo‘shish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate`](../http/part-10.md#api-234)
- **Shart va natija** Admin workspace, map manage yoki order create/edit. net m = kg × 10⁶ / (width_mm × total_gsm). Ishlab chiqarish = net / (1 − waste_percent/100), yuqoriga 500 m qadam.
- **Rad va istisno** Foiz berilmasa 5, 0 mumkin, 100 va yuqori yoki manfiy rad. Noma’lum material rad. Oddiy en kadr o‘lchami × soni + qo‘shimcha, ko‘p mahsulotda useful_width + qo‘shimcha.
- **Ta’sir va saqlanadigan holat** Qo‘shimcha odatda 15 mm. Rezina 50 mm ga yuqoriga, 50…1300. Minimal qolip kadrlar eni va rezinaning kattasidan 50 mm ortiq. Hisoblash o‘zi order yaratmaydi.
- **ERP** [`src/http/handlers/calculate.rs:16`](../../../src/http/handlers/calculate.rs#L16) `calculate_route` · [`src/core/formula.rs:19`](../../../src/core/formula.rs#L19) `DEFAULT_EDGE_ALLOWANCE_MM` · [`src/core/formula/calculation.rs:36`](../../../src/core/formula/calculation.rs#L36) `calculate_with_material_catalog` · [`src/core/formula/calculation.rs:155`](../../../src/core/formula/calculation.rs#L155) `production_lengths` · [`src/core/formula/calculation.rs:200`](../../../src/core/formula/calculation.rs#L200) `derive_width_mm` · [`src/core/formula/calculation.rs:238`](../../../src/core/formula/calculation.rs#L238) `min_mold_size_mm` · [`src/core/formula/calculation.rs:288`](../../../src/core/formula/calculation.rs#L288) `rubber_size`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:40`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L40) `calculate`
- **Tekshiruv** **ERP** [`calculates_formula_with_waste_and_rounding`:8](../../../src/core/formula_tests.rs#L8) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-002) · [Iz](../trace/calc.md#br-calc-002)
- **O‘zgarish ta’siri** [BR-CALC-003](../rules/calc.md#br-calc-003) Qatlam variantini tanlash · [BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish

## BR-CALC-003

**Qatlam variantini tanlash** — aralash rulonlar rejasini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`material_taminotchi`](../roles/material_taminotchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140) · [`GET /v1/mobile/layer-roll-readings`](../http/part-11.md#api-245)
- **Shart va natija** Alternativ qatlamda mos skanlar bitta spetsifikatsiyaga kelsa plan almashtiriladi. Turli spetsifikatsiyalar aralashsa mavjud qatlam rejasi qoladi.
- **Rad va istisno** Bo‘sh skan yoki alternatives yo‘q → o‘zgarish yo‘q. Runtime mix uchun qatlamda aralashlik va musbat GSM dalili kerak.
- **Ta’sir va saqlanadigan holat** Har qatlamda Σ(used_mm × GSM)/Σused_mm. Kuzatilmagan qatlamda plan yoki primary, har bond uchun 2.5 GSM. Yangilangan reja va amaldagi taxminni ajrating.
- **ERP** [`src/core/formula/scan_plan.rs:17`](../../../src/core/formula/scan_plan.rs#L17) `select_planned_layers_from_scans` · [`src/core/formula/runtime_mix.rs:47`](../../../src/core/formula/runtime_mix.rs#L47) `estimate` · [`src/core/formula/runtime_mix.rs:75`](../../../src/core/formula/runtime_mix.rs#L75) `estimate`
- **V2** [`lib/src/core/api/admin/mobile_api_layer_roll_journal.dart:116`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116) `layerRollJournal`
- **Saqlash** [`src/db/postgres_production_map/layer_roll_readings.rs:196`](../../../src/db/postgres_production_map/layer_roll_readings.rs#L196) `runtime_estimate_tx`
- **Tekshiruv** **ERP** [`scanned_roll_auto_selects_matching_layer_alternative`:233](../../../src/core/formula_tests.rs#L233) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-003) · [Iz](../trace/calc.md#br-calc-003)
- **O‘zgarish ta’siri** [BR-MATERIAL-008](../rules/material.md#br-material-008) Qatlam hisoblagichi · [BR-CALC-002](../rules/calc.md#br-calc-002) Buyurtma metrajini hisoblash

## BR-CALC-004

**V2 andozani topish** — mos buyurtma o‘lchamini ko‘rsatish. **VERIFIED** · V2

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate`](../http/part-10.md#api-234)
- **Shart va natija** sourceMapId bog‘lanishi oldin, keyin raqam va kod, so‘ng mahsulot hamda en mosligi. Saqlangan musbat og‘irlik andozadan ustun.
- **Rad va istisno** Mahsulot mosligida yarim mm tolerantlik. Yaroqli kg yoki en yo‘q bo‘lsa so‘rov qurilmaydi.
- **Ta’sir va saqlanadigan holat** Bu lokal tanlov. Andozasiz map bir kadrli request tarmog‘iga o‘tishi mumkin. Server tanlangan andoza egasini shu funksiya bilan tekshirmaydi.
- **V2** [`lib/src/features/production/logic/order_calculation.dart:18`](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L18) `productionOrderKg` · [`lib/src/features/production/logic/order_calculation.dart:34`](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L34) `orderTemplateForMap` · [`lib/src/features/production/logic/order_calculation.dart:62`](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L62) `orderTemplateForMap` · [`lib/src/features/production/logic/order_calculation.dart:85`](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L85) `baseLengthRequest` · [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:40`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L40) `calculate`
- **Tekshiruv** **V2** [`an explicit link wins over suffix, code and product matching`:33](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L33) · o‘tdi [V01](../test-runs.md#v01). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-004) · [Iz](../trace/calc.md#br-calc-004)
- **O‘zgarish ta’siri** [BR-CALC-002](../rules/calc.md#br-calc-002) Buyurtma metrajini hisoblash · [BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish

## BR-CALC-005

**Yakun metrikalarini tekshirish** — hisobot turiga mos o‘lchovni talab qilish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140)
- **Shart va natija** Bosma Complete uchun bo‘yoq qaytishi yoki report, total_waste, kg va metr. To‘liq laminatsiya uchun kamida bir turdagi leftover, total, kg va metr. Qisman laminatsiyada kg va metr.
- **Rad va istisno** Oddiy positive helper 0 ni rad etadi. Flexo lak film qoldig‘i noldan farqli bo‘lolmaydi. Lak, layer dispositions va oraliq Rezka total uchun non-negative yo‘l bor.
- **Ta’sir va saqlanadigan holat** Pause ga yakuniy chiqindi avtomatik qo‘shilmaydi. reported_waste_kg musbat total bo‘lsa shu qiymatni, aks holda musbat kategoriyalar yig‘indisini oladi.
- **ERP** [`src/core/production_map/progress_session/service_progress_metrics.rs:63`](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L63) `reported_waste_kg` · [`src/core/production_map/progress_session/service_progress_metrics.rs:90`](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L90) `validated_progress_metrics` · [`src/core/production_map/progress_session/service_progress_metrics.rs:143`](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L143) `validated_progress_metrics` · [`src/core/production_map/progress_session/service_progress_metrics.rs:271`](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L271) `validate_progress_metrics` · [`src/core/production_map/progress_session/service_progress_metrics.rs:346`](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L346) `bosma_completion_metrics_are_complete`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart:111`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L111) `_adminApparatusQueueActionResultBackend`
- **Saqlash** [`migrations/postgres/0001_mini_erp_foundation.sql:339`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L339) `mini_order_progress_events`
- **Tekshiruv** **ERP** [`bosma_complete_requires_or_persists_completion_metrics`:55](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L55) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-005) · [Iz](../trace/calc.md#br-calc-005)
- **O‘zgarish ta’siri** [BR-REZKA-004](../rules/rezka.md#br-rezka-004) Rezka chiqindisini yakunlash · [BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · [BR-RUN-007](../rules/run.md#br-run-007) Finish / Complete

## BR-CALC-006

**Hisob materiali va variantini saqlash** — qatlam hisobini yagona zichlik yoki mikron asosida yuritish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/calculate-materials`](../http/part-01.md#api-014) · [`PUT /v1/mobile/admin/calculate-materials`](../http/part-01.md#api-015)
- **Shart va natija** GET uchun AdminAccess yoki xaritani o‘qish yoki boshqarish huquqi. PUT uchun AdminAccess. Bo‘sh bo‘lmagan, normallashtirilganda noyob, 120 belgigacha nom. Zichlik chekli va manfiy emas.
- **Rad va istisno** Variantsiz zichlik musbat. Variantda mikron musbat va takrorlanmaydi, hisoblangan GSM chekli va musbat. Mos bo‘lmasa rad.
- **Ta’sir va saqlanadigan holat** Variantlar mikron bo‘yicha tartiblanadi, eski coefficient GSM dan tiklanadi, first_layer_coefficient bo‘shatiladi. Katalog sinxronlanishi saqlashdan oldin bor, ikki yozuvning birga qaytishi tasdiqlanmadi.
- **ERP** [`src/http/handlers/admin/calculate_materials.rs:40`](../../../src/http/handlers/admin/calculate_materials.rs#L40) `calculate_materials` · [`src/http/handlers/admin/calculate_materials.rs:106`](../../../src/http/handlers/admin/calculate_materials.rs#L106) `sync_catalog_item` · [`src/core/calculate_materials_parts/part_01.rs:146`](../../../src/core/calculate_materials_parts/part_01.rs#L146) `normalize_material` · [`src/core/calculate_materials_parts/part_01.rs:234`](../../../src/core/calculate_materials_parts/part_01.rs#L234) `ensure_unique_name` · [`src/core/calculate_materials_parts/part_01.rs:212`](../../../src/core/calculate_materials_parts/part_01.rs#L212) `normalize_material`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:120`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L120) `upsertCalculateMaterial`
- **Saqlash** [`src/db/postgres_calculate_material.rs:81`](../../../src/db/postgres_calculate_material.rs#L81) `upsert` · [`src/db/postgres_calculate_material.rs:52`](../../../src/db/postgres_calculate_material.rs#L52) `save_on` · [`src/db/postgres_calculate_material.rs:93`](../../../src/db/postgres_calculate_material.rs#L93) `upsert`
- **Tekshiruv** **ERP** [`normalizes_density_and_sorts_material_variants`:91](../../../src/core/calculate_materials_parts/part_02.rs#L91) · o‘tdi [E17](../test-runs.md#e17). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-006) · [Iz](../trace/calc.md#br-calc-006)
- **O‘zgarish ta’siri** [BR-CALC-002](../rules/calc.md#br-calc-002) Buyurtma metrajini hisoblash · [BR-CALC-003](../rules/calc.md#br-calc-003) Qatlam variantini tanlash · [BR-CALC-007](../rules/calc.md#br-calc-007) Hisob materiallarini tartiblash

## BR-CALC-007

**Hisob materiallarini tartiblash** — faol tanlovlarning to‘liq tartibini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`PUT /v1/mobile/admin/calculate-materials/sequence`](../http/part-01.md#api-016)
- **Shart va natija** Admin ish maydoni (AdminAccess yoki brigader va BrigaderAccess) bilan barcha faol ID aynan bir martadan beriladi → ko‘rsatilgan tartib saqlanadi.
- **Rad va istisno** Faol element tushib qolishi, dublikat, begona yoki nofaol ID rad.
- **Ta’sir va saqlanadigan holat** Nofaol materiallar faol ro‘yxatdan keyin qoladi. Parallel tahrir uchun alohida kutilgan versiya sharti topilmadi.
- **ERP** [`src/http/handlers/admin/calculate_materials.rs:19`](../../../src/http/handlers/admin/calculate_materials.rs#L19) `calculate_material_sequence` · [`src/core/calculate_materials_parts/part_01.rs:407`](../../../src/core/calculate_materials_parts/part_01.rs#L407) `reorder_calculate_materials` · [`src/http/handlers/admin/system/auth.rs:52`](../../../src/http/handlers/admin/system/auth.rs#L52) `require_capability` · [`src/core/admin/service/roles.rs:92`](../../../src/core/admin/service/roles.rs#L92) `principal_has_admin_workspace_access`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:178`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L178) `reorderCalculateMaterials`
- **Saqlash** [`src/db/postgres_calculate_material.rs:111`](../../../src/db/postgres_calculate_material.rs#L111) `reorder` · [`src/db/postgres_calculate_material.rs:52`](../../../src/db/postgres_calculate_material.rs#L52) `save_on` · [`src/db/postgres_calculate_material.rs:120`](../../../src/db/postgres_calculate_material.rs#L120) `reorder`
- **Tekshiruv** **ERP** [`sequence_keeps_hidden_materials_fixed_and_survives_edits`:7](../../../src/core/calculate_materials_parts/part_02.rs#L7) · o‘tdi [E17](../test-runs.md#e17). [Testlar va yetishmagan ssenariy](../coverage/calc.md#br-calc-007) · [Iz](../trace/calc.md#br-calc-007)
- **O‘zgarish ta’siri** [BR-CALC-006](../rules/calc.md#br-calc-006) Hisob materiali va variantini saqlash · [BR-CALC-004](../rules/calc.md#br-calc-004) V2 andozani topish
