# Uskuna va xodim

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-machine) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/machine.md) · [Kirish va SQL](../trace/machine.md) · [Sinovlar](../coverage/machine.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-MACHINE-001

**Uskuna doirasini olish** — faol kesish uskunalarini ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`rezka_master`](../roles/rezka_master.md), [`aparatchi`](../roles/aparatchi.md), [`customer`](../roles/customer.md)
- **Kirish** [`GET /v1/mobile/rezka-master/workers`](../http/part-18.md#api-412) · [`GET /v1/mobile/admin/production-maps/sequence`](../http/part-07.md#api-156)
- **Shart va natija** Master → rezka_apparatus ichidagi Active ID lar. Aparatchi → assignment, eski customer kaliti fallback bo‘lishi mumkin.
- **Rad va istisno** Lookup xatosida bo‘sh ro‘yxat. show_all bayrog‘i master yoki kesimga biriktirilgan aparatchining doirasini kengaytirmaydi.
- **Ta’sir va saqlanadigan holat** Ko‘rinadigan tab yozish ruxsatini almashtirmaydi. Master doirasi har so‘rovda hisoblanadi.
- **ERP** [`src/app.rs:144`](../../../src/app.rs#L144) `principal_assigned_apparatus` · [`src/app.rs:160`](../../../src/app.rs#L160) `show_all_worker_apparatus` · [`src/core/admin/service/roles.rs:193`](../../../src/core/admin/service/roles.rs#L193) `principal_assigned_apparatus` · [`src/core/admin/service/roles.rs:273`](../../../src/core/admin/service/roles.rs#L273) `principal_assignment`
- **V2** [`lib/src/app/access/role_routes.dart:3`](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L3) `rezkaMasterRoutes`
- **Tekshiruv** **ERP** [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes`:90](../../../src/http/admin_route_tests/rezka_master.rs#L90) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-001) · [Iz](../trace/machine.md#br-machine-001)
- **O‘zgarish ta’siri** [BR-ACCESS-004](../rules/access.md#br-access-004) Rezka ish maydoni · [BR-MACHINE-002](../rules/machine.md#br-machine-002) Kesuvchini biriktirish · [BR-ACCESS-008](../rules/access.md#br-access-008) Rol, guruh va apparatni tayinlash · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) Cancel Start · [BR-PAUSE-006](../rules/pause.md#br-pause-006) Re-pause bajarish · [BR-CLOSE-002](../rules/close.md#br-close-002) Reopen · [BR-WASTE-002](../rules/waste.md#br-waste-002) Quti va sikllarni ko‘rish

## BR-MACHINE-002

**Kesuvchini biriktirish** — faqat kesish ro‘yxatini almashtirish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`rezka_master`](../roles/rezka_master.md), [`aparatchi`](../roles/aparatchi.md)
- **Kirish** [`GET /v1/mobile/rezka-master/workers`](../http/part-18.md#api-412) · [`PUT /v1/mobile/rezka-master/workers`](../http/part-18.md#api-413)
- **Shart va natija** Master va oldindan kesish biriktiruvi bor ishchi. previous_apparatus_ids joriy to‘plamga teng → tanlangan faol kesish ID lari qo‘yiladi.
- **Rad va istisno** Bo‘sh yoki begona tanlov rad. Eskirgan previous → rezka_assignment_changed. Olib tashlanayotgan ID da o‘sha ishchining ochiq ishi bo‘lsa blocked_apparatus_ids qaytadi.
- **Ta’sir va saqlanadigan holat** Kesishdan boshqa ID, role_id, item group saqlanadi. Upsertdan keyin inventory invalidation va notify_live. Shu service nusxasidagi maxsus PUT umumiy yozish qulfini oladi. Oddiy queue-action esa shu to‘siqning o‘qish qulfini olgach assignmentni qayta o‘qiydi.
- **ERP** [`src/http/handlers/admin/rezka_master.rs:225`](../../../src/http/handlers/admin/rezka_master.rs#L225) `assign_worker` · [`src/http/handlers/admin/rezka_master.rs:265`](../../../src/http/handlers/admin/rezka_master.rs#L265) `assign_worker` · [`src/http/handlers/admin/rezka_master.rs:295`](../../../src/http/handlers/admin/rezka_master.rs#L295) `assign_worker` · [`src/http/handlers/admin/rezka_master.rs:231`](../../../src/http/handlers/admin/rezka_master.rs#L231) `assign_worker` · [`src/core/production_map/service_parts/resolve_canonical_apparatus.rs:91`](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L91) `queue_action_guard` · [`src/core/production_map/service_mutation_guard.rs:51`](../../../src/core/production_map/service_mutation_guard.rs#L51) `scoped` · [`src/http/handlers/admin/production_maps/queue_actions.rs:171`](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L171) `production_map_queue_action` · [`src/http/handlers/admin/production_maps/queue_actions.rs:175`](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L175) `production_map_queue_action` · [`src/core/production_map/service_parts/resolve_canonical_apparatus.rs:171`](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L171) `queue_progress_action_guard`
- **V2** [`lib/src/core/api/admin/mobile_api_rezka_master.dart:41`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L41) `rezkaMasterAssignWorker` · [`lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:189`](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L189) `_saveWorkerApparatus`
- **Saqlash** [`src/store/role_store.rs:66`](../../../src/store/role_store.rs#L66) `put_role_assignment`
- **Tekshiruv** **ERP** [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices`:171](../../../src/http/admin_route_tests/rezka_master.rs#L171) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-002) · [Iz](../trace/machine.md#br-machine-002)
- **O‘zgarish ta’siri** [BR-MACHINE-001](../rules/machine.md#br-machine-001) Uskuna doirasini olish · [BR-RUN-001](../rules/run.md#br-run-001) Start

## BR-MACHINE-003

**Rezka parametrlarini saqlash** — yorliq nusxasi va bobinani boshqarish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`rezka_master`](../roles/rezka_master.md)
- **Kirish** [`GET /v1/mobile/rezka-master/order-settings`](../http/part-17.md#api-408) · [`PUT /v1/mobile/rezka-master/order-settings`](../http/part-18.md#api-409)
- **Shart va natija** Master doirasida kamida bir linear stage va Released yoki InProgress. null flag → false. Guard ostida ikkala flag yangilanadi.
- **Rad va istisno** training, template, begona order → 404. Tugagan → conflict. Joriy juftlik ham istakdan, ham previous dan farq qilsa conflict. Aynan istalgan qiymatni qayta berish o‘tadi.
- **Ta’sir va saqlanadigan holat** map saqlanadi. include_bobina_in_net faqat oxirgi ish bosqichi Rezka bo‘lsa netto shartiga kiradi. Cancel fingerprintga ta’sirini tekshir.
- **ERP** [`src/http/handlers/admin/rezka_master.rs:21`](../../../src/http/handlers/admin/rezka_master.rs#L21) `require_order_scope` · [`src/http/handlers/admin/rezka_master.rs:90`](../../../src/http/handlers/admin/rezka_master.rs#L90) `order_settings` · [`src/core/production_map/catalog/definition.rs:78`](../../../src/core/production_map/catalog/definition.rs#L78) `includes_bobina_in_output_net`
- **V2** [`lib/src/core/api/admin/mobile_api_rezka_master.dart:52`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L52) `rezkaMasterSaveOrderSettings` · [`lib/src/features/production/presentation/orders/order_helpers.dart:35`](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/order_helpers.dart#L35) `_saveRezkaOrderOptions`
- **Saqlash** [`migrations/postgres/0001_mini_erp_foundation.sql:139`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) `mini_production_maps`
- **Tekshiruv** **ERP** [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope`:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-003) · [Iz](../trace/machine.md#br-machine-003)
- **O‘zgarish ta’siri** [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) Cancel Start · [BR-CALC-001](../rules/calc.md#br-calc-001) Rulon netto va qoldiq · [BR-PADDON-002](../rules/paddon.md#br-paddon-002) Paddon boshqaruv sozlamasi · [BR-QR-003](../rules/qr.md#br-qr-003) Rulon qiymatini tuzatish

## BR-MACHINE-004

**Bosma tomonini tanlash** — buyurtma va eslab qolingan qiymatni moslash. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`rezka_master`](../roles/rezka_master.md)
- **Kirish** [`PUT /v1/mobile/rezka-master/print-side`](../http/part-18.md#api-411)
- **Shart va natija** Tegishli stage mavjud → order lock va FOR UPDATE ostida standard_print_side yoziladi, defaulted false.
- **Rad va istisno** training, template yoki mos stage yo‘q → MapNotFound. Joriy qiymat previous ham, istalgan ham bo‘lmasa PrintSideChanged. Bu validatorda lifecycle filtri yo‘q.
- **Ta’sir va saqlanadigan holat** calculation_json andozaga o‘girilsa remember_print_side shu transaction ichida. Commitdan so‘ng live.
- **ERP** [`src/http/handlers/admin/rezka_master.rs:131`](../../../src/http/handlers/admin/rezka_master.rs#L131) `print_side` · [`src/core/production_map/catalog/definition.rs:60`](../../../src/core/production_map/catalog/definition.rs#L60) `validate_print_side_update` · [`src/core/production_map/catalog/service_parts/next_order_number.rs:303`](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L303) `set_order_print_side`
- **V2** [`lib/src/core/api/admin/mobile_api_rezka_master.dart:4`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L4) `rezkaMasterSavePrintSide` · [`lib/src/features/production/presentation/orders/module_pages.dart:1296`](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/module_pages.dart#L1296) `_confirmChange`
- **Saqlash** [`src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs:5`](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L5) `set_order_print_side`
- **Tekshiruv** **ERP** [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope`:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · o‘tdi [E03](../test-runs.md#e03). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-004) · [Iz](../trace/machine.md#br-machine-004)
- **O‘zgarish ta’siri** [BR-MACHINE-003](../rules/machine.md#br-machine-003) Rezka parametrlarini saqlash · [BR-MAP-001](../rules/map.md#br-map-001) Xarita saqlash

## BR-MACHINE-005

**Laminatsiya yorliqlarini sozlash** — plyonka va WIP qoldiq yorliqlarini mustaqil yoqish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/lamination-settings`](../http/part-04.md#api-086) · [`PUT /v1/mobile/admin/production-maps/lamination-settings`](../http/part-04.md#api-087)
- **Shart va natija** GET uchun AdminAccess yoki map read/manage yoki queue read/manage. PUT uchun admin yoki brigader va AdminAccess. Yangi ikkita maydondan kamida biri yoki yagona eski layer_remainders_required.
- **Rad va istisno** Legacy va yangi bayroqlar birga yoki hammasi yo‘q bo‘lsa rad. Qoldiqni hisobotda ko‘rsatish majburiyati chop etishdan alohida.
- **Ta’sir va saqlanadigan holat** Bitta SQL UPDATE berilmagan kalitni saqlaydi, umumiy eski qiymat ikkala bayroqning AND natijasi. Muallif, vaqt va live yangilanadi.
- **ERP** [`src/http/handlers/admin/production_maps/lamination_settings.rs:11`](../../../src/http/handlers/admin/production_maps/lamination_settings.rs#L11) `production_map_lamination_settings` · [`src/core/production_map/layer_remainder.rs:347`](../../../src/core/production_map/layer_remainder.rs#L347) `update_lamination_label_settings`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart:340`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L340) `laminationLabelSettings`
- **Saqlash** [`src/db/postgres_production_map/lamination_settings.rs:26`](../../../src/db/postgres_production_map/lamination_settings.rs#L26) `update` · [`src/db/postgres_production_map/lamination_settings.rs:34`](../../../src/db/postgres_production_map/lamination_settings.rs#L34) `update`
- **Tekshiruv** **ERP** [`only_managers_change_independent_labels_while_reporting_stays_available`:96](../../../tests/lamination_settings.rs#L96) · o‘tdi [E05](../test-runs.md#e05). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-005) · [Iz](../trace/machine.md#br-machine-005)
- **O‘zgarish ta’siri** [BR-HISTORY-011](../rules/history.md#br-history-011) Laminatsiya smenasini topshirish · [BR-WIP-006](../rules/wip.md#br-wip-006) Qatlam qoldig‘ini qaytarish

## BR-MACHINE-006

**Ishchi guruhini tuzish yoki qayta nomlash** — jamoa jadvali va uskuna ruxsatini ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/worker-groups`](../http/part-10.md#api-221) · [`PUT /v1/mobile/admin/worker-groups`](../http/part-10.md#api-222)
- **Shart va natija** AdminAccess, canonical apparat ID, guruh kodi va mavjud xodimlar. Kod normalizatsiyadan so‘ng 1–64 bayt. Smena odatda kunduz, 08:00–20:00, 6 kun, monday. 1–7 kun yoki 0 default.
- **Rad va istisno** Bitta guruh ichidagi takror ID lar registrsiz qisqaradi. Boshqa guruhdagi ishchi, mavjud bo‘lmagan previous yoki band yangi guruh, noto‘g‘ri vaqt va hafta kuni rad.
- **Ta’sir va saqlanadigan holat** Oldingi kalitli nomlash eski nusxani olib tashlaydi. DB guruh o‘zgarishlarini lock qiladi. Group saqlash apparatni role assignment ga yozmaydi.
- **ERP** [`src/http/handlers/admin/workers_profiles.rs:284`](../../../src/http/handlers/admin/workers_profiles.rs#L284) `worker_groups` · [`src/core/worker_groups/normalize.rs:7`](../../../src/core/worker_groups/normalize.rs#L7) `normalize_input` · [`src/core/worker_groups/normalize.rs:74`](../../../src/core/worker_groups/normalize.rs#L74) `normalize_time` · [`src/core/worker_groups.rs:172`](../../../src/core/worker_groups.rs#L172) `apply_worker_group_mutation`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart:310`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L310) `isPreviousGroup`
- **Saqlash** [`src/db/postgres_worker_group.rs:36`](../../../src/db/postgres_worker_group.rs#L36) `upsert_group` · [`src/db/postgres_worker_group.rs:103`](../../../src/db/postgres_worker_group.rs#L103) `ensure_workers_active` · [`src/db/postgres_worker_group.rs:190`](../../../src/db/postgres_worker_group.rs#L190) `save_group` · [`src/db/postgres_worker_group.rs:45`](../../../src/db/postgres_worker_group.rs#L45) `upsert_group` · [`src/db/postgres_worker_group.rs:74`](../../../src/db/postgres_worker_group.rs#L74) `lock_worker_group_mutations`
- **Tekshiruv** **ERP** [`worker_group_accepts_custom_codes_schedule_and_rejects_duplicate_workers`:17](../../../src/core/worker_groups/tests.rs#L17) · o‘tdi [E17](../test-runs.md#e17). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-006) · [Iz](../trace/machine.md#br-machine-006)
- **O‘zgarish ta’siri** [BR-ACCESS-008](../rules/access.md#br-access-008) Rol, guruh va apparatni tayinlash · [BR-ACCESS-011](../rules/access.md#br-access-011) Aparatchini faol ro‘yxatdan chiqarish · [BR-HISTORY-003](../rules/history.md#br-history-003) Bosqich ishtirokchilari

## BR-MACHINE-007

**Uskuna yaratish, tahrirlash va faoliyatini tugatish** — fizik identifikator va reviziya tarixini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`material_taminotchi`](../roles/material_taminotchi.md), [`qolipchi`](../roles/qolipchi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/admin/apparatus`](../http/part-01.md#api-001) · [`GET /v1/mobile/admin/apparatus/options`](../http/part-01.md#api-013) · [`POST /v1/mobile/admin/apparatus`](../http/part-01.md#api-002) · [`GET /v1/mobile/admin/apparatus/{id}`](../http/part-01.md#api-008) · [`PUT /v1/mobile/admin/apparatus/{id}`](../http/part-01.md#api-010) · [`PATCH /v1/mobile/admin/apparatus/{id}`](../http/part-01.md#api-009) · [`DELETE /v1/mobile/admin/apparatus/{id}`](../http/part-01.md#api-007)
- **Shart va natija** Ro‘yxat uchun authorize_apparatus grantlaridan biri. Masterga faol Rezka. Options uchun qo‘shimcha map read yoki manage. Yozish ProductionMapManage va 1–128 baytli idempotency-key. Update, patch va retire joriy revision bilan.
- **Rad va istisno** Apparatus ID va physical_asset_id o‘zgarmaydi. Eskirgan revision, legacy nomgina berilgan draft, retired yoki artefakt integrity xatosi rad. Yangi ID va mavjud revision ajratiladi.
- **Ta’sir va saqlanadigan holat** Advisory lock, tekshiruv, AASX, revision, joriy head, proyeksiya va outbox bir tx. DELETE retire sababini saqlaydi. Eski history ID bo‘yicha. Kalit command_id bo‘lishi HTTP takrorida o‘zi success kafolati emas.
- **ERP** [`src/http/handlers/admin/system/apparatus.rs:7`](../../../src/http/handlers/admin/system/apparatus.rs#L7) `apparatus_options` · [`src/http/handlers/admin/system/apparatus.rs:62`](../../../src/http/handlers/admin/system/apparatus.rs#L62) `apparatus` · [`src/http/handlers/admin/system/apparatus.rs:103`](../../../src/http/handlers/admin/system/apparatus.rs#L103) `apparatus_detail` · [`src/http/handlers/admin/mod.rs:156`](../../../src/http/handlers/admin/mod.rs#L156) `canonical_command_metadata` · [`src/core/apparatus_standard/service/repository.rs:195`](../../../src/core/apparatus_standard/service/repository.rs#L195) `materialize_revision`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart:163`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L163) `adminCreateApparatus` · [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart:274`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L274) `adminPatchCanonicalApparatus`
- **Saqlash** [`src/db/postgres_canonical_apparatus/mutations.rs:30`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L30) `commit` · [`src/db/postgres_canonical_apparatus/mutations.rs:279`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L279) `cas_head` · [`src/db/postgres_canonical_apparatus/mutations.rs:245`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245) `insert_revision` · [`src/db/postgres_canonical_apparatus/projections.rs:28`](../../../src/db/postgres_canonical_apparatus/projections.rs#L28) `write_runtime_projection` · [`src/db/postgres_canonical_apparatus/mutations.rs:336`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336) `insert_outbox` · [`src/db/postgres_canonical_apparatus/mutations.rs:217`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L217) `insert_identity` · [`src/db/postgres_canonical_apparatus/mutations.rs:57`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L57) `commit`
- **Tekshiruv** **ERP** [`admin_can_create_list_and_rename_canonical_apparatus`:266](../../../src/http/admin_route_tests/warehouses_groups.rs#L266) · o‘tdi [E16](../test-runs.md#e16). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-007) · [Iz](../trace/machine.md#br-machine-007)
- **O‘zgarish ta’siri** [BR-MACHINE-001](../rules/machine.md#br-machine-001) Uskuna doirasini olish · [BR-MACHINE-008](../rules/machine.md#br-machine-008) Uskuna AASX faylini olish va almashtirish · [BR-MACHINE-009](../rules/machine.md#br-machine-009) Apparatlar to‘plamini boshqarish · [BR-QUEUE-003](../rules/queue.md#br-queue-003) Siyosatni almashtirish · [BR-MACHINE-011](../rules/machine.md#br-machine-011) Zavod xaritasi obyektini bog‘lash

## BR-MACHINE-008

**Uskuna AASX faylini olish va almashtirish** — import qilingan konfiguratsiya egasini saqlash. **IMPLEMENTED** · ERP alohida

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/apparatus/{id}/aasx`](../http/part-01.md#api-011) · [`POST /v1/mobile/admin/apparatus/{id}/aasx`](../http/part-01.md#api-012)
- **Shart va natija** ProductionMapManage. POST uchun 16 MiB gacha yuklama, musbat If-Match revision hamda command metadata. Paket parse va canonicalize qilinadi.
- **Rad va istisno** Fayldagi apparatus_id endpointga mos bo‘lmasa IdentityConflict. Yaroqsiz paket, yo‘q yoki 0 revision va fizik ID almashuvi rad.
- **Ta’sir va saqlanadigan holat** GET no-store, POST oddiy revision commit orqali yangi tarix, hash va live beradi. V2 bevosita import chaqiruvi tasdiqlanmadi.
- **ERP** [`src/http/handlers/admin/system/apparatus_aasx.rs:13`](../../../src/http/handlers/admin/system/apparatus_aasx.rs#L13) `apparatus_aasx` · [`src/http/handlers/admin/system/apparatus_aasx.rs:92`](../../../src/http/handlers/admin/system/apparatus_aasx.rs#L92) `expected_revision` · [`src/core/apparatus_standard/service/mod.rs:232`](../../../src/core/apparatus_standard/service/mod.rs#L232) `replace_from_aasx` · [`src/core/apparatus_standard/service/repository.rs:214`](../../../src/core/apparatus_standard/service/repository.rs#L214) `materialize_revision`
- **Saqlash** [`src/db/postgres_canonical_apparatus/mutations.rs:78`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L78) `commit` · [`src/db/postgres_canonical_apparatus/mutations.rs:245`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245) `insert_revision` · [`src/db/postgres_canonical_apparatus/projections.rs:28`](../../../src/db/postgres_canonical_apparatus/projections.rs#L28) `write_runtime_projection` · [`src/db/postgres_canonical_apparatus/mutations.rs:336`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336) `insert_outbox`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-008) · [Iz](../trace/machine.md#br-machine-008)
- **O‘zgarish ta’siri** [BR-MACHINE-007](../rules/machine.md#br-machine-007) Uskuna yaratish, tahrirlash va faoliyatini tugatish · [BR-MATERIAL-009](../rules/material.md#br-material-009) Apparatning material talabini o‘zgartirish

## BR-MACHINE-009

**Apparatlar to‘plamini boshqarish** — saralash to‘plamini uskunaning o‘zidan ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/apparatus-collections`](../http/part-01.md#api-003) · [`POST /v1/mobile/admin/apparatus-collections`](../http/part-01.md#api-004) · [`PUT /v1/mobile/admin/apparatus-collections/{id}`](../http/part-01.md#api-006) · [`DELETE /v1/mobile/admin/apparatus-collections/{id}`](../http/part-01.md#api-005)
- **Shart va natija** O‘qish authorize_apparatus orqali. Yozish ProductionMapManage. 1–80 belgili nom, 500 tagacha faol canonical a’zo. Takrorlar ID bo‘yicha yig‘iladi. PUT va DELETE uchun musbat joriy revision.
- **Rad va istisno** Yaroqsiz yoki inactive ID, bo‘sh nom, mos kelmagan revision rad. Kirishdagi 500 chegara deduplikatsiyadan oldin.
- **Ta’sir va saqlanadigan holat** To‘plam va a’zolar o‘zgaradi. Canonical apparat, assignment va fizik tarix qayta yozilmaydi. Delete revisionni qayta tekshiradi.
- **ERP** [`src/http/handlers/admin/system/apparatus_collections.rs:3`](../../../src/http/handlers/admin/system/apparatus_collections.rs#L3) `apparatus_collections` · [`src/http/handlers/admin/system/apparatus_collections.rs:31`](../../../src/http/handlers/admin/system/apparatus_collections.rs#L31) `apparatus_collection` · [`src/core/apparatus_collections.rs:152`](../../../src/core/apparatus_collections.rs#L152) `resolve_apparatus`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:38`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L38) `adminCreateApparatusCollection`
- **Saqlash** [`src/db/postgres_apparatus_collection.rs:101`](../../../src/db/postgres_apparatus_collection.rs#L101) `update` · [`src/db/postgres_apparatus_collection.rs:155`](../../../src/db/postgres_apparatus_collection.rs#L155) `delete` · [`migrations/postgres/0075_apparatus_collections.sql:1`](../../../migrations/postgres/0075_apparatus_collections.sql#L1) `mini_apparatus_collections` · [`src/db/postgres_apparatus_collection.rs:120`](../../../src/db/postgres_apparatus_collection.rs#L120) `update` · [`src/db/postgres_apparatus_collection.rs:169`](../../../src/db/postgres_apparatus_collection.rs#L169) `delete`
- **Tekshiruv** **ERP** [`admin_creates_and_lists_custom_apparatus_collection_without_mutating_apparatus`:4](../../../src/http/admin_route_tests/apparatus_collections.rs#L4) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-009) · [Iz](../trace/machine.md#br-machine-009)
- **O‘zgarish ta’siri** [BR-MACHINE-007](../rules/machine.md#br-machine-007) Uskuna yaratish, tahrirlash va faoliyatini tugatish · [BR-ACCESS-008](../rules/access.md#br-access-008) Rol, guruh va apparatni tayinlash

## BR-MACHINE-010

**Ishlab chiqarish joyini apparatga bog‘lash** — joy nomi o‘zgarsa ham manzilni saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/factory-locations`](../http/part-02.md#api-027) · [`POST /v1/mobile/admin/factory-locations`](../http/part-02.md#api-028) · [`PUT /v1/mobile/admin/factory-locations/{id}`](../http/part-02.md#api-029) · [`PUT /v1/mobile/admin/factory-locations/{id}/apparatus`](../http/part-02.md#api-030)
- **Shart va natija** FactoryLocationManage. Nom bilan joy yaratiladi. Yangilashda name yoki active. Apparatlar alohida almashtiriladi, faol canonical ID lar ishlatiladi. Bo‘sh ro‘yxat bog‘lanishni yechadi.
- **Rad va istisno** Bo‘sh yoki boshqa joydagi nom, yo‘q yoki retired apparat va title orqali tanlash rad. Bir xil ID lar takrorlanmaydi.
- **Ta’sir va saqlanadigan holat** Joy ID o‘zgarmaydi. Apparat ko‘rinish nomi qayta o‘qiladi. Fizik inventory placement va ishchi role assignment mustaqil.
- **ERP** [`src/http/handlers/admin/system/factory_locations.rs:3`](../../../src/http/handlers/admin/system/factory_locations.rs#L3) `factory_locations` · [`src/http/handlers/admin/system/factory_locations.rs:50`](../../../src/http/handlers/admin/system/factory_locations.rs#L50) `factory_location_apparatus` · [`src/core/factory_locations_parts/part_01.rs:110`](../../../src/core/factory_locations_parts/part_01.rs#L110) `update` · [`src/core/factory_locations_parts/part_01.rs:163`](../../../src/core/factory_locations_parts/part_01.rs#L163) `resolve_apparatus`
- **V2** [`lib/src/core/api/admin/mobile_api_factory_locations.dart:216`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L216) `adminReplaceFactoryLocationApparatus`
- **Saqlash** [`src/db/postgres_factory_location.rs:90`](../../../src/db/postgres_factory_location.rs#L90) `replace_apparatus` · [`src/db/postgres_factory_location.rs:114`](../../../src/db/postgres_factory_location.rs#L114) `replace_apparatus`
- **Tekshiruv** **ERP** [`admin_factory_location_flow_keeps_identity_when_apparatus_changes`:6](../../../src/http/admin_route_tests/factory_locations.rs#L6) · o‘tdi [E17](../test-runs.md#e17). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-010) · [Iz](../trace/machine.md#br-machine-010)
- **O‘zgarish ta’siri** [BR-MACHINE-007](../rules/machine.md#br-machine-007) Uskuna yaratish, tahrirlash va faoliyatini tugatish · [BR-STOCK-002](../rules/stock.md#br-stock-002) Aktivni joylashtirish · [BR-MACHINE-011](../rules/machine.md#br-machine-011) Zavod xaritasi obyektini bog‘lash

## BR-MACHINE-011

**Zavod xaritasi obyektini bog‘lash** — parallel tahrirda apparat joyini yo‘qotmaslik. **VERIFIED** · V2

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/apparatus`](../http/part-01.md#api-001) · [`GET /v1/mobile/admin/apparatus/{id}`](../http/part-01.md#api-008) · [`PATCH /v1/mobile/admin/apparatus/{id}`](../http/part-01.md#api-009)
- **Shart va natija** V2 da avval apparatni qayta o‘qiydi. Canonical obyekt oldingi kuzatilgan qiymatga mos bo‘lsa joriy revision bilan placement yozadi. Bo‘sh obyekt null yuboradi. Mavjud nishon bilan teng bo‘lsa yangi yozuvsiz qaytadi.
- **Rad va istisno** Ikki bosish, begona egali obyekt, o‘zgargan joy rad. V2 retired uchun ulashni to‘sadi, yechishni so‘rashi mumkin. ERP revision va retired cheklovlari mustaqil. Boshqa maydon to‘qnashuvida bir marta qayta urinish.
- **Ta’sir va saqlanadigan holat** Kech kelgan GET yangi joyni almashtirmaydi. Javob yo‘qolsa o‘qish bilan solishtiradi. Qayta o‘qish ham ishlamasa uncertain. FactoryLocation va inventar joylashuvi avtomatik ko‘chmaydi.
- **ERP** [`src/http/handlers/admin/system/apparatus.rs:103`](../../../src/http/handlers/admin/system/apparatus.rs#L103) `apparatus_detail` · [`src/core/apparatus_standard/service/repository.rs:195`](../../../src/core/apparatus_standard/service/repository.rs#L195) `materialize_revision`
- **V2** [`lib/src/app/access/role_routes.dart:17`](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L17) `brigaderRoutes` · [`lib/src/app/access/route_capabilities.dart:185`](../../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L185) `AppRoutes.adminFactoryMap` · [`lib/src/features/admin/presentation/admin_factory_map_screen_helpers_part_01.dart:68`](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_helpers_part_01.dart#L68) `initState` · [`lib/src/features/admin/logic/factory_map_bindings.dart:19`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L19) `FactoryMapBindings` · [`lib/src/features/admin/logic/factory_map_bindings.dart:105`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L105) `save`
- **Saqlash** [`src/db/postgres_canonical_apparatus/mutations.rs:30`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L30) `commit` · [`src/db/postgres_canonical_apparatus/mutations.rs:245`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245) `insert_revision` · [`src/db/postgres_canonical_apparatus/projections.rs:28`](../../../src/db/postgres_canonical_apparatus/projections.rs#L28) `write_runtime_projection` · [`src/db/postgres_canonical_apparatus/mutations.rs:336`](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336) `insert_outbox`
- **Tekshiruv** **V2** [`attach, unlink, reattach persist and use fresh revisions`:42](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L42) · o‘tdi [V10](../test-runs.md#v10). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-011) · [Iz](../trace/machine.md#br-machine-011)
- **O‘zgarish ta’siri** [BR-MACHINE-007](../rules/machine.md#br-machine-007) Uskuna yaratish, tahrirlash va faoliyatini tugatish · [BR-MACHINE-010](../rules/machine.md#br-machine-010) Ishlab chiqarish joyini apparatga bog‘lash · [BR-STOCK-002](../rules/stock.md#br-stock-002) Aktivni joylashtirish

## BR-MACHINE-012

**Zavod xaritasida rulonni sanash** — fizik qoldiq sonini kilogrammdan ajratish. **VERIFIED** · V2

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/inventory/locations`](../http/part-02.md#api-033) · [`GET /v1/mobile/admin/inventory/assets`](../http/part-02.md#api-031) · [`GET /v1/mobile/admin/items`](../http/part-02.md#api-045) · [`GET /v1/mobile/admin/item-groups/tree`](../http/part-02.md#api-044) · [`GET /v1/mobile/admin/warehouses/live`](../http/part-10.md#api-219)
- **Shart va natija** V2 joriy foydalanuvchi joylari uchun 500 tadan oxirigacha o‘qiydi. Faol state, rawMaterial, available, musbat chekli qty, mahsulot guruhi Rulon yoki uning avlodi bo‘lsa fizik ID bir marta sanaladi.
- **Rad va istisno** Takror yoki bo‘sh ref, katalogda yo‘q mahsulot yoki tugallanmagan sahifa ishonchli nol bermaydi. Siklli guruh cheksiz aylanmaydi. Mounted yoki sarflangan rulon hisobdan chiqadi.
- **Ta’sir va saqlanadigan holat** Yangi deb ko‘rsatish chegarasi 30 soniya. O‘qish orasida event kelsa eski nusxa tashlanadi. Qaytgan rulon mos holatda yana hisobga kiradi. Bu hisob inventar balansiga yozmaydi.
- **V2** [`lib/src/app/access/role_routes.dart:17`](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L17) `brigaderRoutes` · [`lib/src/features/admin/presentation/admin_factory_map_screen_helpers_part_01.dart:72`](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_helpers_part_01.dart#L72) `initState` · [`lib/src/features/admin/logic/factory_map_stock.dart:23`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L23) `FactoryMapStock` · [`lib/src/features/admin/logic/factory_map_stock.dart:36`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L36) `freshness` · [`lib/src/features/admin/logic/factory_map_stock.dart:129`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L129) `refresh` · [`lib/src/features/admin/logic/factory_map_stock.dart:253`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L253) `isRoll` · [`lib/src/features/admin/logic/factory_map_stock.dart:275`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L275) `stateRollInventory`
- **Tekshiruv** **V2** [`counts physical available Rulon descendants, not kg, item name or order`:76](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L76) · o‘tdi [V10](../test-runs.md#v10). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-012) · [Iz](../trace/machine.md#br-machine-012)
- **O‘zgarish ta’siri** [BR-STOCK-001](../rules/stock.md#br-stock-001) Inventar va joylarni o‘qish · [BR-STOCK-008](../rules/stock.md#br-stock-008) Inventar va ombor o‘zgarishlarini kuzatish · [BR-MATERIAL-002](../rules/material.md#br-material-002) Material bog‘lash

## BR-MACHINE-013

**Xaritada apparat tayyorligini ko‘rsatish** — WIP mavjudligini start ruxsatidan ajratish. **VERIFIED** · V2

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/sequence`](../http/part-07.md#api-156) · [`GET /v1/mobile/admin/production-maps/live`](../http/part-04.md#api-093)
- **Shart va natija** Yopilgan yoki tugagan holat, frozen va control nomuvofiqligi oldin tekshiriladi. Requeued holat alohida. Pending da oldingi yoki opening scanRequired va allows(start) birga bo‘lsa wipReady, ruxsatsiz wipWaiting. Kutish waitingWip.
- **Rad va istisno** Boshqa takroriy node control i ayni alternativ guruhga mos kelmasa ishlatilmaydi. Jarayonda filtriga print_preflight, in_progress, paused kiradi. Tugagan faqat completed. Barchasi asl tartibda qoladi.
- **Ta’sir va saqlanadigan holat** Rang va filtr mahalliy ko‘rsatkich. Queue action uchun ERP qayta tekshiradi. Status o‘zgarishi o‘zicha sessiya, rezerv yoki iste’mol yozmaydi.
- **V2** [`lib/src/app/access/route_capabilities.dart:185`](../../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L185) `AppRoutes.adminFactoryMap` · [`lib/src/features/admin/logic/factory_map_live.dart:125`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_live.dart#L125) `payload` · [`lib/src/features/admin/presentation/admin_factory_map_screen_models_part_02.dart:214`](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_models_part_02.dart#L214) `build` · [`lib/src/features/production/logic/factory_map_status.dart:61`](../../../../accord_mobile_v2/lib/src/features/production/logic/factory_map_status.dart#L61) `productionQueueDisplayStatus` · [`lib/src/features/production/logic/factory_map_status.dart:206`](../../../../accord_mobile_v2/lib/src/features/production/logic/factory_map_status.dart#L206) `productionMapStageDisplayStatus` · [`lib/src/features/production/logic/factory_map_status.dart:273`](../../../../accord_mobile_v2/lib/src/features/production/logic/factory_map_status.dart#L273) `factoryMapMachineStatus` · [`lib/src/features/admin/logic/factory_map_order_filter.dart:22`](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_order_filter.dart#L22) `factoryMapOrderMatchesFilter`
- **Tekshiruv** **V2** [`waiting input is ready even while its producer is not complete`:39](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L39) · o‘tdi [V10](../test-runs.md#v10). [Testlar va yetishmagan ssenariy](../coverage/machine.md#br-machine-013) · [Iz](../trace/machine.md#br-machine-013)
- **O‘zgarish ta’siri** [BR-SYNC-011](../rules/sync.md#br-sync-011) Navbat kartasi holatini tanlash · [BR-RUN-001](../rules/run.md#br-run-001) Start · [BR-WIP-001](../rules/wip.md#br-wip-001) WIP yo‘lini aniqlash
