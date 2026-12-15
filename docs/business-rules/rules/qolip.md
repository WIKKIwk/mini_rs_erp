# Qolip aylanishi

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-qolip) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/qolip.md) · [Kirish va SQL](../trace/qolip.md) · [Sinovlar](../coverage/qolip.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-QOLIP-001

**Bosma uchun qolipni tekshirish** — ish boshlashda to‘g‘ri fizik to‘plamni olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/qolip-validate`](../http/part-06.md#api-139) · [`GET /v1/mobile/admin/production-maps/order-scan-bootstrap`](../http/part-05.md#api-110) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140)
- **Shart va natija** Qolip talab qiluvchi apparat, order, tegishli scope. Bo‘sh skan talablar ro‘yxatini qaytaradi. Qo‘lda bir to‘liq muqobil to‘plam va talab qilingan extensionlar. Ko‘p mahsulotda mos umumiy to‘plam.
- **Rad va istisno** Aralash variant, boshqa mahsulot, qayta ishlash, arxiv, paddon, ko‘chirish, boshqa ishchidagi checkout yoki faol order egallagan kod rad. Training alohida. Oddiy katalog kodi uchun fizik joy yo‘qligi har doim rad emas.
- **Ta’sir va saqlanadigan holat** Tekshirishning o‘zi checkout bermaydi. Startda ayni ishchidagi ochiq checkout saqlanadi yoki locationdan yangi checkout va session lock yoziladi. Muvaffaqiyatsiz commitda checkout ham qolmasligi testda bor.
- **ERP** [`src/http/handlers/admin/production_maps/qolip_validation.rs:18`](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L18) `production_map_qolip_validate` · [`src/http/handlers/admin/production_maps/queue_actions.rs:144`](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L144) `production_map_queue_action` · [`src/core/qolip/service_shared_sets.rs:78`](../../../src/core/qolip/service_shared_sets.rs#L78) `required_qolips_for_layout` · [`src/core/qolip/service_impl_parts/part_01.rs:359`](../../../src/core/qolip/service_impl_parts/part_01.rs#L359) `prepare_qolip_for_order_start` · [`src/http/handlers/admin/production_maps/order_scan_bootstrap.rs:48`](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L48) `production_map_order_scan_bootstrap`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart:278`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart#L278) `adminValidateProductionMapQolipDetails`
- **Saqlash** [`src/db/postgres_production_map/qolip/session_helpers.rs:138`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L138) `reject_qolip_in_use_tx` · [`src/db/postgres_production_map/qolip/session_helpers.rs:254`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L254) `validate_qolip_set_with_confirmation_tx`
- **Tekshiruv** **ERP** [`bosma_queue_start_requires_qolip_scan_even_without_product_spec`:114](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-001) · [Iz](../trace/qolip.md#br-qolip-001)
- **O‘zgarish ta’siri** [BR-RUN-001](../rules/run.md#br-run-001) Start · [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) Avtomatik qolipni tasdiqlash · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) Qolipni ishchiga berish

## BR-QOLIP-002

**Avtomatik qolipni tasdiqlash** — qo‘lda skan o‘rnini tasdiqlangan tarkib bilan to‘ldirish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`aparatchi`](../roles/aparatchi.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/qolip-start-settings`](../http/part-06.md#api-137) · [`PUT /v1/mobile/admin/production-maps/qolip-start-settings`](../http/part-06.md#api-138) · [`POST /v1/mobile/admin/production-maps/qolip-validate`](../http/part-06.md#api-139) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140)
- **Shart va natija** Sozlama GET AdminAccess yoki ProductionMapRead, PUT AdminAccess va admin yoki brigader. Yoqilsa operatorga tayyor to‘plamlar, policy_revision va fingerprint beriladi. Start yoki qayta tekshiruv talab qiluvchi Resume da tasdiq.
- **Rad va istisno** Training, qolip talab qilmaydigan uskuna, aralash skan va tasdiq, o‘zgargan versiya yoki a’zo, tayyor bo‘lmagan set rad. Qolip tayyor bo‘lsa ham material va start_allowed saqlanadi.
- **Ta’sir va saqlanadigan holat** Readiness o‘qish. Amalda policy va set qayta tekshiriladi. Yozuvda real qolip kodlari va snapshot saqlanadi. Sozlamani o‘chirish eski tasdiqni yaroqsiz qiladi. Oldingi qiymat yana yozilsa revision o‘sha holatda. Qiymat o‘zgarganda revision bittaga ortadi va start_policy hodisasi ayni tranzaksiyada yoziladi.
- **ERP** [`src/http/handlers/admin/production_maps/qolip_start.rs:10`](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L10) `production_map_qolip_start_settings` · [`src/http/handlers/admin/production_maps/qolip_start.rs:75`](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L75) `automatic_readiness` · [`src/http/handlers/admin/production_maps/qolip_start.rs:282`](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L282) `resolve_automatic_codes` · [`src/http/handlers/admin/production_maps/queue_actions.rs:156`](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L156) `production_map_queue_action` · [`src/core/production_map/qolip_start.rs:49`](../../../src/core/production_map/qolip_start.rs#L49) `automatic_qolip_set_fingerprint`
- **V2** [`lib/src/core/api/admin/mobile_api_qolip_start_settings.dart:114`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_qolip_start_settings.dart#L114) `setQolipAutomaticConfirmationEnabled` · [`lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart:101`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L101) `_adminApparatusQueueActionResultBackend`
- **Saqlash** [`src/db/postgres_production_map/qolip_start_settings.rs:6`](../../../src/db/postgres_production_map/qolip_start_settings.rs#L6) `load` · [`src/db/postgres_production_map/qolip/session_helpers.rs:248`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L248) `validate_automatic_qolip_set_tx` · [`src/db/postgres_production_map/qolip_start_settings.rs:26`](../../../src/db/postgres_production_map/qolip_start_settings.rs#L26) `update` · [`src/db/postgres_production_map/qolip_start_settings.rs:28`](../../../src/db/postgres_production_map/qolip_start_settings.rs#L28) `update` · [`src/db/postgres_production_map/qolip_start_settings.rs:32`](../../../src/db/postgres_production_map/qolip_start_settings.rs#L32) `update` · [`src/db/postgres_production_map/qolip_start_settings.rs:37`](../../../src/db/postgres_production_map/qolip_start_settings.rs#L37) `update` · [`src/db/postgres_production_map/qolip_start_settings.rs:60`](../../../src/db/postgres_production_map/qolip_start_settings.rs#L60) `require_automatic_tx`
- **Tekshiruv** **ERP** [`qolip_automatic_start_ready_read_is_non_mutating_and_start_records_physical_set`:271](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L271) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-002) · [Iz](../trace/qolip.md#br-qolip-002)
- **O‘zgarish ta’siri** [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish · [BR-MATERIAL-001](../rules/material.md#br-material-001) Start materialini tekshirish · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) Resume da qolipni qayta olish

## BR-QOLIP-003

**Resume da qolipni qayta olish** — eski sessiya izini va fizik egalikni ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/qolip-validate`](../http/part-06.md#api-139) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140)
- **Shart va natija** Qayta olish talab qilinsa eski muqobil a’zolar, kod, rang, o‘lcham, set va extension mosligi tekshiriladi. Mos tarixdan tegishli to‘plam qayta ishlatilishi mumkin.
- **Rad va istisno** O‘zgargan tarkibda yangi tasdiq. Qaytarilgan fizik checkout butunlay qayta olinmasdan Resume rad. Keyingi laminatsiyaning tarixiy seti Bosma fizik qulfi degani emas. PG da inventar transferi rad. Ochiq checkout ning issued_to_ref qiymati session.worker_ref bilan registrsiz solishtiriladi. Ochiq checkout ham, musbat location qoldig‘i ham bo‘lmagan katalog kodi uchun shu tekshiruvda istisno bor.
- **Ta’sir va saqlanadigan holat** Eski ishlab chiqarish tarixini o‘chirmasdan checkout va lock qayta tekshiriladi. Faqat tarixiy kodni bilish yetmaydi.
- **ERP** [`src/core/production_map/qolip/resume.rs:4`](../../../src/core/production_map/qolip/resume.rs#L4) `reusable_qolips_for_resume` · [`src/core/production_map/qolip/resume.rs:24`](../../../src/core/production_map/qolip/resume.rs#L24) `reusable_specs` · [`src/http/handlers/admin/production_maps/qolip_validation.rs:155`](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L155) `production_map_qolip_validate` · [`src/core/qolip/service_impl_parts/part_01.rs:432`](../../../src/core/qolip/service_impl_parts/part_01.rs#L432) `prepare_qolip_code_for_order_reacquisition`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart:278`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart#L278) `adminValidateProductionMapQolipDetails`
- **Saqlash** [`src/db/postgres_production_map/qolip/session_helpers.rs:98`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L98) `validate_reacquired_qolip_checkouts_tx` · [`src/db/postgres_production_map/qolip/returns.rs:55`](../../../src/db/postgres_production_map/qolip/returns.rs#L55) `validate_returned_qolip_resume_tx` · [`src/db/postgres_production_map/qolip/session_helpers.rs:115`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L115) `validate_reacquired_qolip_checkouts_tx` · [`src/db/postgres_production_map/qolip/session_helpers.rs:120`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L120) `validate_reacquired_qolip_checkouts_tx` · [`src/db/postgres_production_map/qolip/session_helpers.rs:124`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L124) `validate_reacquired_qolip_checkouts_tx` · [`src/db/postgres_production_map/qolip/session_helpers.rs:129`](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L129) `validate_reacquired_qolip_checkouts_tx`
- **Tekshiruv** **ERP** [`physical_qolip_return_requires_full_reacquisition_before_resuming`:8](../../../src/core/production_map/tests/qolip_returns.rs#L8) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-003) · [Iz](../trace/qolip.md#br-qolip-003)
- **O‘zgarish ta’siri** [BR-PAUSE-002](../rules/pause.md#br-pause-002) Resume · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) Qolipni joyga qaytarish · [BR-MAP-004](../rules/map.md#br-map-004) Freeze ni bekor qilish va Unfreeze

## BR-QOLIP-004

**Qolipni ishchiga berish** — joydagi haqiqiy qoldiqni ijrochi bilan bog‘lash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/qolip/workers`](../http/part-17.md#api-388) · [`GET /v1/mobile/qolip/checkouts`](../http/part-15.md#api-346) · [`POST /v1/mobile/qolip/checkouts`](../http/part-15.md#api-347)
- **Shart va natija** QolipManage yoki admin workspace, ochiq blok va tanilgan ishchi. Joyning joriy identifikatori, mahsulot, kod va musbat son mos. Brigaderning qolip yo‘lidagi umumiy filtri GET bilan cheklangan.
- **Rad va istisno** Begona manba, o‘zgargan joy, band session, noto‘g‘ri guruh va ortiqcha dona rad. Ikki marta berish umumiy idempotent buyruq sifatida tasdiqlanmadi.
- **Ta’sir va saqlanadigan holat** Yetarli miqdorda location kamayadi, nol bo‘lsa satr o‘chadi. Yangi open checkout. V2 ko‘p tanlov va ERP yakka POST chegarasi alohida.
- **ERP** [`src/http/handlers/qolip/support.rs:271`](../../../src/http/handlers/qolip/support.rs#L271) `ensure_qolip_access` · [`src/http/handlers/qolip_parts/part_02.rs:10`](../../../src/http/handlers/qolip_parts/part_02.rs#L10) `checkouts` · [`src/core/qolip/normalize.rs:235`](../../../src/core/qolip/normalize.rs#L235) `normalize_checkout` · [`src/core/qolip/service_impl_parts/part_02.rs:94`](../../../src/core/qolip/service_impl_parts/part_02.rs#L94) `issue_checkout`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart:11`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L11) `qolipIssueCheckout`
- **Saqlash** [`src/db/postgres_qolip/checkouts.rs:23`](../../../src/db/postgres_qolip/checkouts.rs#L23) `save_checkout_tx` · [`src/db/postgres_qolip/checkouts.rs:132`](../../../src/db/postgres_qolip/checkouts.rs#L132) `save_checkout_tx`
- **Tekshiruv** **ERP** [`qolip_checkout_decrements_location_and_rejects_overdraw`:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-004) · [Iz](../trace/qolip.md#br-qolip-004)
- **O‘zgarish ta’siri** [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) Qolipni joyga qaytarish

## BR-QOLIP-005

**Qolipni joyga qaytarish** — ish bilan band bo‘lmagan qolipni omborga tiklash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/qolip/checkouts/return-preview`](../http/part-15.md#api-349) · [`POST /v1/mobile/qolip/checkouts/return`](../http/part-15.md#api-348)
- **Shart va natija** Ochiq checkout, ko‘rinadigan manba. Avvalgi yoki tanlangan katak. Frozen va Completed session, bosma bo‘lmagan jarayon, to‘xtagan order yoki frozen, completed, pending navbat blocks_return dan o‘tadi.
- **Rad va istisno** Print in_progress yoki print_preflight, queue yo‘q bo‘lsa Active session, boshqa holatlarda tegishli navbat boshi bloklashi mumkin. Yopilgan checkout takrori va mos kelmagan katak rad.
- **Ta’sir va saqlanadigan holat** Shartli open → returned, qoldiq tiklanadi va sessionning fizik egaligi bo‘shatiladi. Keyingi Resume qayta olishni talab qilishi mumkin. Tarix saqlanadi.
- **ERP** [`src/http/handlers/qolip_parts/part_02.rs:118`](../../../src/http/handlers/qolip_parts/part_02.rs#L118) `checkout_return_preview` · [`src/http/handlers/qolip_parts/part_02.rs:148`](../../../src/http/handlers/qolip_parts/part_02.rs#L148) `checkout_return`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart:187`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L187) `qolipReturnCheckout`
- **Saqlash** [`src/db/postgres_production_map/qolip/returns.rs:199`](../../../src/db/postgres_production_map/qolip/returns.rs#L199) `blocks_return` · [`src/db/postgres_production_map/qolip/returns.rs:340`](../../../src/db/postgres_production_map/qolip/returns.rs#L340) `release_returned_qolips_tx` · [`src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs:80`](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L80) `return_checkout_once`
- **Tekshiruv** **ERP** [`qolip_return_restores_stock_and_move_changes_cell`:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-005) · [Iz](../trace/qolip.md#br-qolip-005)
- **O‘zgarish ta’siri** [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) Resume da qolipni qayta olish · [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) Blok va katakni boshqarish · [BR-MAP-003](../rules/map.md#br-map-003) Freeze so‘rovi · [BR-CLOSE-002](../rules/close.md#br-close-002) Reopen

## BR-QOLIP-006

**Blok va katakni boshqarish** — qolip joyini kod va qoldiq bilan mos yuritish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/qolip/blocks`](../http/part-15.md#api-341) · [`POST /v1/mobile/qolip/blocks`](../http/part-15.md#api-342) · [`PUT /v1/mobile/qolip/blocks`](../http/part-15.md#api-343) · [`DELETE /v1/mobile/qolip/blocks`](../http/part-15.md#api-340) · [`GET /v1/mobile/qolip/locations`](../http/part-15.md#api-351) · [`POST /v1/mobile/qolip/locations`](../http/part-15.md#api-352) · [`POST /v1/mobile/qolip/locations/move`](../http/part-15.md#api-353) · [`POST /v1/mobile/qolip/locations/move-batch`](../http/part-15.md#api-354)
- **Shart va natija** Ruxsatli blok. Joy uchun kod, musbat size va quantity. Qator bitta ASCII harf bilan 1–13 ustun yoki ikkalasi yo‘q. Batch move 1–100. Brigaderga routerda o‘qish.
- **Rad va istisno** Yaroqsiz juftlik, eski manzil, boshqa blokka vakolatsiz o‘tish va to‘la blokni o‘chirish bloklanadi. Ochiq checkout bo‘lsa blokni o‘chirishga yo‘l yo‘q.
- **Ta’sir va saqlanadigan holat** Rename mavjud manzillarni saqlaydi. Ko‘chirish checkoutga aylantirmaydi. DB batchda hamma tanlovni bir transactionda ko‘chiradi.
- **ERP** [`src/http/handlers/qolip_parts/part_01.rs:2`](../../../src/http/handlers/qolip_parts/part_01.rs#L2) `blocks` · [`src/http/handlers/qolip_parts/part_01.rs:159`](../../../src/http/handlers/qolip_parts/part_01.rs#L159) `ensure_qolip_block_is_empty` · [`src/http/handlers/qolip_parts/part_02.rs:187`](../../../src/http/handlers/qolip_parts/part_02.rs#L187) `location_move` · [`src/http/handlers/qolip_parts/part_02.rs:240`](../../../src/http/handlers/qolip_parts/part_02.rs#L240) `location_move_batch` · [`src/core/qolip/normalize.rs:46`](../../../src/core/qolip/normalize.rs#L46) `normalize_location` · [`src/core/qolip/normalize.rs:190`](../../../src/core/qolip/normalize.rs#L190) `normalize_row_letter`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart:99`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L99) `qolipUpdateBlock` · [`lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart:5`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L5) `qolipMoveLocations`
- **Saqlash** [`src/db/postgres_qolip/locations.rs:194`](../../../src/db/postgres_qolip/locations.rs#L194) `move_locations_to_cells` · [`src/db/postgres_qolip/locations.rs:74`](../../../src/db/postgres_qolip/locations.rs#L74) `save_location` · [`src/db/postgres_qolip/locations.rs:332`](../../../src/db/postgres_qolip/locations.rs#L332) `move_location_to_cell_in_transaction`
- **Tekshiruv** **ERP** [`qolip_batch_move_moves_all_selected_locations_to_one_cell_atomically`:308](../../../src/http/admin_route_tests/qolip_return_move.rs#L308) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-006) · [Iz](../trace/qolip.md#br-qolip-006)
- **O‘zgarish ta’siri** [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) Qolipni ishchiga berish · [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) Katak va qolip QR

## BR-QOLIP-007

**Katak va qolip QR** — ombor manzili bilan qolip identifikatorini farqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/qolip/scan`](../http/part-16.md#api-380) · [`GET /v1/mobile/qolip/cell-qr`](../http/part-15.md#api-344) · [`POST /v1/mobile/qolip/cell-qr/print`](../http/part-15.md#api-345) · [`POST /v1/mobile/qolip/code-qr/print`](../http/part-15.md#api-350)
- **Shart va natija** Qolip huquqi va blok yoki spec egasi bo‘yicha doira. Katak QR qayta ishlatiladi. Qolip skanida slash saqlanadi. Offline label tayyorlash mavjud.
- **Rad va istisno** Arxivdagi, paddondagi, rework, transfer yoki ishda band kodga tegishli conflict. Material ta’minotchisi qolip code-qr chop etolmaydi. Brigader POST qilolmaydi.
- **Ta’sir va saqlanadigan holat** QR lookup checkout bermaydi. Katakni chop etishdan oldin ruxsat tekshiriladi. Qayta bosish stockka tegmaydi.
- **ERP** [`src/http/handlers/qolip_print_scan.rs:1`](../../../src/http/handlers/qolip_print_scan.rs#L1) `scan` · [`src/http/handlers/qolip_print_scan.rs:126`](../../../src/http/handlers/qolip_print_scan.rs#L126) `cell_qr_print` · [`src/http/handlers/qolip_print_scan.rs:195`](../../../src/http/handlers/qolip_print_scan.rs#L195) `code_qr_print` · [`src/core/qolip/normalize_qr.rs:8`](../../../src/core/qolip/normalize_qr.rs#L8) `qolip_scan_code_from_qr`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart:299`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L299) `qolipScanQr`
- **Saqlash** [`src/db/postgres_qolip/cell_qr.rs:7`](../../../src/db/postgres_qolip/cell_qr.rs#L7) `save_cell_qr`
- **Tekshiruv** **ERP** [`qolip_cell_qr_print_reuses_same_payload_for_same_cell`:8](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L8) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-007) · [Iz](../trace/qolip.md#br-qolip-007)
- **O‘zgarish ta’siri** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) Blok va katakni boshqarish · [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) Qolip paddoni va arxiv

## BR-QOLIP-008

**Mahsulot va qolip katalogi** — mavjud qolipni to‘g‘ri mahsulot va ombordan topish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`material_taminotchi`](../roles/material_taminotchi.md)
- **Kirish** [`GET /v1/mobile/qolip/products`](../http/part-16.md#api-370) · [`GET /v1/mobile/qolip/products/page`](../http/part-16.md#api-376) · [`GET /v1/mobile/qolip/products/detail`](../http/part-16.md#api-372) · [`GET /v1/mobile/qolip/products/cover`](../http/part-16.md#api-371) · [`POST /v1/mobile/qolip/order-products`](../http/part-15.md#api-356) · [`POST /v1/mobile/qolip/product-specs`](../http/part-16.md#api-367) · [`POST /v1/mobile/qolip/product-specs/batch`](../http/part-16.md#api-368) · [`DELETE /v1/mobile/qolip/product-specs`](../http/part-16.md#api-366)
- **Shart va natija** QolipManage yoki admin workspace. Biriktirilgan doira va spec egasi. Sahifa 1–200, qidiruvga mos cursor. Material ta’minotchisi RawMaterialAssign bilan faqat order-products yo‘lida ko‘pi bilan 50 ta bo‘sh bo‘lmagan ID so‘rashi mumkin.
- **Rad va istisno** Bo‘sh mahsulot, guruh, kod, musbat bo‘lmagan o‘lcham yoki begona ombor rad. Ochiq checkoutli mahsulotni o‘chirish bloklanadi. Brigader GET bilan chegaralangan.
- **Ta’sir va saqlanadigan holat** Batch saqlash bitta amal. Bo‘sh joylarni o‘chirish va tarixni ajratish zarur. V2 katalog sahifasi aniq kod bo‘yicha qidirishning o‘rnini bosmaydi.
- **ERP** [`src/http/handlers/qolip/catalog.rs:81`](../../../src/http/handlers/qolip/catalog.rs#L81) `catalog_page` · [`src/http/handlers/qolip/order_products.rs:8`](../../../src/http/handlers/qolip/order_products.rs#L8) `order_products` · [`src/http/handlers/qolip_parts/part_01.rs:291`](../../../src/http/handlers/qolip_parts/part_01.rs#L291) `product_specs` · [`src/http/handlers/qolip/support.rs:132`](../../../src/http/handlers/qolip/support.rs#L132) `resolve_qolip_spec_warehouse` · [`src/core/qolip/normalize.rs:111`](../../../src/core/qolip/normalize.rs#L111) `normalize_product_spec` · [`src/core/qolip/service_impl_parts/part_01.rs:186`](../../../src/core/qolip/service_impl_parts/part_01.rs#L186) `upsert_product_specs`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_catalog.dart:24`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog.dart#L24) `qolipCatalogPage` · [`lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart:291`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L291) `qolipSaveProductSpecsBatch`
- **Saqlash** [`src/db/postgres_qolip/catalog_page.rs:7`](../../../src/db/postgres_qolip/catalog_page.rs#L7) `load`
- **Tekshiruv** **ERP** [`qolip_catalog_revalidates_data_and_authorization_before_304`:5](../../../src/http/admin_route_tests/qolip_products_cache.rs#L5) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-008) · [Iz](../trace/qolip.md#br-qolip-008)
- **O‘zgarish ta’siri** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) To‘plamni tuzish, nomlash va ulashish · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish

## BR-QOLIP-009

**To‘plamni tuzish, nomlash va ulashish** — muqobil yoki umumiy qoliplar tarkibini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/qolip/sets`](../http/part-16.md#api-381) · [`POST /v1/mobile/qolip/sets`](../http/part-16.md#api-382) · [`POST /v1/mobile/qolip/sets/create`](../http/part-16.md#api-383) · [`POST /v1/mobile/qolip/sets/rename`](../http/part-16.md#api-384) · [`GET /v1/mobile/qolip/shared-sets`](../http/part-17.md#api-385) · [`POST /v1/mobile/qolip/shared-sets`](../http/part-17.md#api-386) · [`POST /v1/mobile/qolip/product-molds`](../http/part-16.md#api-365)
- **Shart va natija** Tegishli omborlar, aniq set_id va tahrirda joriy fingerprint. Shared set uchun materiallashtirilgan a’zolar joriy snapshotga mos. Product-molds uchun 1–1000 o‘zgarish. Brigaderga o‘qish.
- **Rad va istisno** Begona to‘plam, o‘zgargan a’zo yoki fingerprint, mos kelmagan existing_only va takror nom rad. Noaniq topilgan nomni V2 tanlatadi.
- **Ta’sir va saqlanadigan holat** Yangi name set_id ni almashtirmaydi. Shared set reuse bog‘lanishni yozadi va tegishli exclusionni olib tashlashi mumkin. Audit o‘zgarish bilan bir transactionda.
- **ERP** [`src/http/handlers/qolip/management.rs:3`](../../../src/http/handlers/qolip/management.rs#L3) `rename_set` · [`src/http/handlers/qolip/shared_sets.rs:34`](../../../src/http/handlers/qolip/shared_sets.rs#L34) `shared_sets` · [`src/core/qolip/service_shared_sets.rs:146`](../../../src/core/qolip/service_shared_sets.rs#L146) `reuse_shared_set` · [`src/core/qolip/service_management.rs:75`](../../../src/core/qolip/service_management.rs#L75) `edit_product_molds`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_management.dart:231`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L231) `qolipEditSet` · [`lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart:297`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L297) `qolipReuseSet`
- **Saqlash** [`src/db/postgres_qolip/management.rs:113`](../../../src/db/postgres_qolip/management.rs#L113) `rename_set` · [`src/db/postgres_qolip/management.rs:261`](../../../src/db/postgres_qolip/management.rs#L261) `edit_set` · [`src/db/postgres_qolip/shared_sets.rs:97`](../../../src/db/postgres_qolip/shared_sets.rs#L97) `reuse`
- **Tekshiruv** **ERP** [`qolip_set_names_persist_and_enforce_unique_names_and_access`:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-009) · [Iz](../trace/qolip.md#br-qolip-009)
- **O‘zgarish ta’siri** [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) Avtomatik qolipni tasdiqlash · [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) Qolipni boshqa mahsulotga o‘tkazish

## BR-QOLIP-010

**Qolipni boshqa mahsulotga o‘tkazish** — fizik QR va oldingi hisobni saqlab mahsulot bog‘lanishini tuzatish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md)
- **Kirish** [`POST /v1/mobile/qolip/product-transfer`](../http/part-16.md#api-369)
- **Shart va natija** Aynan qolipchi va qolip huquqi, ruxsatli ombor, to‘g‘ri manba va boshqa target, tanlangan kodlar tegishli.
- **Rad va istisno** Admin ham bevosita o‘tkaza olmaydi. Band mahsulot yoki qolip, mavjud target bog‘lanishi va o‘zgargan retry body rad.
- **Ta’sir va saqlanadigan holat** Tarkib lock. Source exclude, target include yoki bazaviy bog‘lanish tiklanadi. mini_engine_events da oldingi va yangi spec va javob. Kod, qoldiq va tarix saqlanadi.
- **ERP** [`src/http/handlers/qolip/product_transfer.rs:5`](../../../src/http/handlers/qolip/product_transfer.rs#L5) `product_transfer`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_product_transfer.dart:6`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_transfer.dart#L6) `qolipTransferProducts`
- **Saqlash** [`src/db/postgres_qolip/product_transfer.rs:7`](../../../src/db/postgres_qolip/product_transfer.rs#L7) `transfer` · [`src/db/postgres_qolip/product_transfer.rs:113`](../../../src/db/postgres_qolip/product_transfer.rs#L113) `transfer` · [`src/db/postgres_qolip/product_transfer.rs:228`](../../../src/db/postgres_qolip/product_transfer.rs#L228) `reject_in_use` · [`src/db/postgres_qolip/product_transfer.rs:16`](../../../src/db/postgres_qolip/product_transfer.rs#L16) `transfer` · [`src/db/postgres_qolip/product_transfer.rs:32`](../../../src/db/postgres_qolip/product_transfer.rs#L32) `transfer` · [`src/db/postgres_qolip/product_transfer.rs:38`](../../../src/db/postgres_qolip/product_transfer.rs#L38) `transfer` · [`src/db/postgres_qolip/product_transfer.rs:45`](../../../src/db/postgres_qolip/product_transfer.rs#L45) `transfer`
- **Tekshiruv** **ERP** [`qolip_product_transfer_requires_qolipchi_even_for_admin`:9](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-010) · [Iz](../trace/qolip.md#br-qolip-010)
- **O‘zgarish ta’siri** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) To‘plamni tuzish, nomlash va ulashish · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) Qayta ishlashga yuborish va qaytarish

## BR-QOLIP-011

**Qayta ishlashga yuborish va qaytarish** — ishlovdagi qolipni ishlab chiqarishdan ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/qolip/reworks`](../http/part-16.md#api-377) · [`POST /v1/mobile/qolip/reworks/send`](../http/part-16.md#api-379) · [`POST /v1/mobile/qolip/reworks/return`](../http/part-16.md#api-378)
- **Shart va natija** Ombor huquqi, amaldagi kodlar. Ochiq tashrif qaytarish uchun rework_id bilan tanlanadi. Bir qismini qaytarish mumkin.
- **Rad va istisno** Allaqachon yuborilgan, transferdagi yoki boshqa egadagi kod rad. Talab qilinadigan kodlardan biri reworkda bo‘lsa butun muqobil to‘plam mavjud bo‘lganda ham blok saqlanishi mumkin. Eski tashrif yangi tashrifni yopa olmaydi.
- **Ta’sir va saqlanadigan holat** Kod locklari, request_id va body solishtirish. Qaytgan satrda vaqt va actor, keyin yangi mileage sikli bir transactionda. Asl joy bo‘yicha ortiqcha nusxa yaratmaydi.
- **ERP** [`src/http/handlers/qolip/reworks.rs:40`](../../../src/http/handlers/qolip/reworks.rs#L40) `send_reworks` · [`src/http/handlers/qolip/reworks.rs:66`](../../../src/http/handlers/qolip/reworks.rs#L66) `return_reworks` · [`src/core/qolip/service_shared_sets.rs:35`](../../../src/core/qolip/service_shared_sets.rs#L35) `require_qolips_available_for_layout`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_reworks.dart:187`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L187) `qolipSendToRework`
- **Saqlash** [`src/db/postgres_qolip/reworks.rs:126`](../../../src/db/postgres_qolip/reworks.rs#L126) `replay` · [`src/db/postgres_qolip/reworks.rs:172`](../../../src/db/postgres_qolip/reworks.rs#L172) `send` · [`src/db/postgres_qolip/reworks.rs:244`](../../../src/db/postgres_qolip/reworks.rs#L244) `receive` · [`src/db/postgres_production_map/qolip/rework_availability.rs:7`](../../../src/db/postgres_production_map/qolip/rework_availability.rs#L7) `require_order_qolips_available_tx` · [`src/db/postgres_qolip/reworks.rs:135`](../../../src/db/postgres_qolip/reworks.rs#L135) `replay` · [`src/db/postgres_qolip/reworks.rs:140`](../../../src/db/postgres_qolip/reworks.rs#L140) `replay` · [`src/db/postgres_qolip/reworks.rs:151`](../../../src/db/postgres_qolip/reworks.rs#L151) `replay` · [`src/db/postgres_qolip/reworks.rs:278`](../../../src/db/postgres_qolip/reworks.rs#L278) `receive`
- **Tekshiruv** **ERP** [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits`:90](../../../src/core/qolip/rework_tests.rs#L90) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-011) · [Iz](../trace/qolip.md#br-qolip-011)
- **O‘zgarish ta’siri** [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) Qolip metrajini yuritish

## BR-QOLIP-012

**Qolip paddoni va arxiv** — ishlatilmayotgan qolipni saqlash yoki qayta muomalaga olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/qolip/paddons`](../http/part-15.md#api-357) · [`GET /v1/mobile/qolip/paddons/detail`](../http/part-15.md#api-359) · [`GET /v1/mobile/qolip/paddons/molds`](../http/part-16.md#api-363) · [`GET /v1/mobile/qolip/storage/revision`](../http/part-17.md#api-387) · [`POST /v1/mobile/qolip/paddons/action`](../http/part-15.md#api-358) · [`POST /v1/mobile/qolip/paddons/qr/print`](../http/part-16.md#api-364) · [`GET /v1/mobile/qolip/archive`](../http/part-14.md#api-335) · [`POST /v1/mobile/qolip/archive/action`](../http/part-14.md#api-336)
- **Shart va natija** Qolip huquqi va ombor doirasi. Brigader GET. Create dan keyin amaldagi expected_revision. Add bir omborda ko‘pi bilan 1000. Remove amaldagi a’zodan. Lock bo‘sh bo‘lmagan paddonga. Unlock faqat locked. Delete faqat bo‘shga.
- **Rad va istisno** Band, boshqa paketda, arxiv, noto‘g‘ri custody, rework yoki transferda bo‘lgan kodni qo‘shish rad. Muhr tahrirni to‘sadi. Arxivda restore yoki inspect. Paddon arxivini yakka kod sifatida tiklab bo‘lmaydi.
- **Ta’sir va saqlanadigan holat** A’zolik va deleted_at tarix bilan, archive snapshot va tashrif ID si. Restore muhrni o‘zi ochmaydi. Ayni actor va request_id retry ombor ruxsatini yana tekshiradi. QR chop alohida, revision kuzatuvi ruxsatni yangilaydi.
- **ERP** [`src/http/handlers/qolip/paddons.rs:10`](../../../src/http/handlers/qolip/paddons.rs#L10) `storage_revision` · [`src/http/handlers/qolip/paddons.rs:99`](../../../src/http/handlers/qolip/paddons.rs#L99) `action` · [`src/http/handlers/qolip/paddons.rs:146`](../../../src/http/handlers/qolip/paddons.rs#L146) `paddon_qr_print`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_storage.dart:269`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L269) `qolipPaddonAction` · [`lib/src/core/api/qolip/mobile_api_qolip_storage.dart:410`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L410) `qolipArchiveAction`
- **Saqlash** [`src/db/postgres_qolip/paddons/actions.rs:42`](../../../src/db/postgres_qolip/paddons/actions.rs#L42) `action` · [`src/db/postgres_qolip/paddons/actions.rs:116`](../../../src/db/postgres_qolip/paddons/actions.rs#L116) `paddon_action` · [`src/db/postgres_qolip/paddons/actions.rs:200`](../../../src/db/postgres_qolip/paddons/actions.rs#L200) `paddon_action` · [`src/db/postgres_qolip/paddons/archive.rs:16`](../../../src/db/postgres_qolip/paddons/archive.rs#L16) `archive_action` · [`src/db/postgres_qolip/paddons/actions.rs:39`](../../../src/db/postgres_qolip/paddons/actions.rs#L39) `event` · [`src/db/postgres_qolip/paddons/actions.rs:50`](../../../src/db/postgres_qolip/paddons/actions.rs#L50) `action` · [`src/db/postgres_qolip/paddons/actions.rs:60`](../../../src/db/postgres_qolip/paddons/actions.rs#L60) `action` · [`src/db/postgres_qolip/paddons/actions.rs:62`](../../../src/db/postgres_qolip/paddons/actions.rs#L62) `action`
- **Tekshiruv** **ERP** [`qolip_paddon_and_archive_routes_deny_unrelated_roles`:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-012) · [Iz](../trace/qolip.md#br-qolip-012)
- **O‘zgarish ta’siri** [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) Katak va qolip QR · [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) Qolipga tegishli ma’lumot va fayl

## BR-QOLIP-013

**Qolipga tegishli ma’lumot va fayl** — mahsulot, joriy paddon va arxiv yozuvini ajratish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/qolip/products/information`](../http/part-16.md#api-373) · [`PUT /v1/mobile/qolip/products/information`](../http/part-16.md#api-374) · [`GET /v1/mobile/qolip/products/information/attachment`](../http/part-16.md#api-375) · [`GET /v1/mobile/qolip/paddons/information`](../http/part-15.md#api-360) · [`PUT /v1/mobile/qolip/paddons/information`](../http/part-16.md#api-361) · [`GET /v1/mobile/qolip/paddons/information/attachment`](../http/part-16.md#api-362) · [`GET /v1/mobile/qolip/archive/paddons/information`](../http/part-15.md#api-337) · [`PUT /v1/mobile/qolip/archive/paddons/information`](../http/part-15.md#api-338) · [`GET /v1/mobile/qolip/archive/paddons/information/attachment`](../http/part-15.md#api-339)
- **Shart va natija** Tegishli mahsulot yoki paddon huquqi, to‘g‘ri arxiv yozuvi. Brigader GET. Izoh 4000 belgigacha, fayl ≤20 MiB, bo‘sh emas. Fayl berilmasa keep yoki remove tanlanadi.
- **Rad va istisno** Manfiy revision, eski versiya, takror maydon, yo‘l belgili nom yoki yangi fayl bilan birga remove rad. Paket qulflanganida ham ma’lumot yozish alohida.
- **Ta’sir va saqlanadigan holat** 0 bilan yaratish, mavjud yozuvda revision bo‘yicha shartli update va actor. Tarkib va stock o‘zgarmaydi.
- **ERP** [`src/http/handlers/qolip/product_information.rs:41`](../../../src/http/handlers/qolip/product_information.rs#L41) `authorize_product` · [`src/http/handlers/qolip/product_information.rs:98`](../../../src/http/handlers/qolip/product_information.rs#L98) `authorize_paddon` · [`src/http/handlers/qolip/product_information.rs:247`](../../../src/http/handlers/qolip/product_information.rs#L247) `parse_edit` · [`src/core/qolip/product_information.rs:9`](../../../src/core/qolip/product_information.rs#L9) `MAX_DETAILS_CHARS`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_product_information.dart:83`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L83) `qolipSaveInformation`
- **Saqlash** [`src/db/postgres_qolip/product_information.rs:99`](../../../src/db/postgres_qolip/product_information.rs#L99) `save` · [`src/db/postgres_qolip/product_information.rs:22`](../../../src/db/postgres_qolip/product_information.rs#L22) `information_key` · [`src/db/postgres_qolip/product_information.rs:28`](../../../src/db/postgres_qolip/product_information.rs#L28) `information_key` · [`src/db/postgres_qolip/product_information.rs:34`](../../../src/db/postgres_qolip/product_information.rs#L34) `information_key` · [`src/db/postgres_qolip/product_information.rs:116`](../../../src/db/postgres_qolip/product_information.rs#L116) `save` · [`src/db/postgres_qolip/product_information.rs:135`](../../../src/db/postgres_qolip/product_information.rs#L135) `save`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-013) · [Iz](../trace/qolip.md#br-qolip-013)
- **O‘zgarish ta’siri** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) Qolip paddoni va arxiv · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) Mahsulot va qolip katalogi

## BR-QOLIP-014

**Qolip metrajini yuritish** — real Bosma chiqishini qayta ishlash sikliga yozish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`qolipchi`](../roles/qolipchi.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/qolip/mileage`](../http/part-15.md#api-355) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140) · [`POST /v1/mobile/admin/production-maps/progress-qr/correct`](../http/part-06.md#api-132) · [`POST /v1/mobile/qolip/reworks/return`](../http/part-16.md#api-378)
- **Shart va natija** Qolip metraji egasi doirasida o‘qiladi. Rework qaytishi yangi sikl boshlaydi. Bosma sessionining fizik egasi va real kodlari, musbat metrli birinchi output kerak. Ishlab chiqarish va tuzatish huquqi alohida.
- **Rad va istisno** Training, demo, origin belgili yoki vaqti yaroqsiz natija qo‘shilmaydi. Keyingi oddiy WIP yangilanishi metrajni oshirmaydi. Sikl yo‘q holati V2 da nol deb berilmaydi.
- **Ta’sir va saqlanadigan holat** batch_id va kod bo‘yicha contribution. Tuzatish avvalgi metrni ayirib yangisini o‘sha siklga qo‘shadi. Yangi sikl eski hissani o‘zlashtirmaydi.
- **ERP** [`src/http/handlers/qolip/mileage.rs:9`](../../../src/http/handlers/qolip/mileage.rs#L9) `mileage`
- **V2** [`lib/src/core/api/qolip/mobile_api_qolip_reworks.dart:379`](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L379) `qolipMileage`
- **Saqlash** [`src/db/postgres_qolip/mileage.rs:23`](../../../src/db/postgres_qolip/mileage.rs#L23) `begin_cycle_tx` · [`src/db/postgres_qolip/mileage.rs:124`](../../../src/db/postgres_qolip/mileage.rs#L124) `capture_session_cycles_tx` · [`src/db/postgres_qolip/mileage.rs:209`](../../../src/db/postgres_qolip/mileage.rs#L209) `production_source` · [`src/db/postgres_qolip/mileage.rs:224`](../../../src/db/postgres_qolip/mileage.rs#L224) `record_new_output_tx` · [`src/db/postgres_qolip/mileage.rs:329`](../../../src/db/postgres_qolip/mileage.rs#L329) `correct_output_tx`
- **Tekshiruv** **ERP** [`each_mold_gets_full_meter_and_only_returned_mold_resets`:193](../../../src/core/qolip/mileage.rs#L193) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/qolip.md#br-qolip-014) · [Iz](../trace/qolip.md#br-qolip-014)
- **O‘zgarish ta’siri** [BR-QR-003](../rules/qr.md#br-qr-003) Rulon qiymatini tuzatish · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) Qayta ishlashga yuborish va qaytarish
