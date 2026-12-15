# QR va chop etish

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-qr) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/qr.md) · [Kirish va SQL](../trace/qr.md) · [Sinovlar](../coverage/qr.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-QR-001

**QR lookup** — rulonning mosligini tekshirish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/progress-qr/lookup`](../http/part-06.md#api-134)
- **Shart va natija** Admin, map manage/read yoki queue manage. Scoped so‘rovda order_id va apparatus birga. Worker assigned, master uchun skan qilingan order ham scope ichida.
- **Rad va istisno** Yarim scope rad. require_active_order bo‘lsa freeze holati keyingi yo‘l xatosidan oldin tekshiriladi. Training alohida. Scopesiz ma’lumot ko‘rish claim emas.
- **Ta’sir va saqlanadigan holat** Natija batch va yo‘l talqini. Hech bir rulon lookup bilan band bo‘lmaydi. Start manbani qayta tekshiradi.
- **ERP** [`src/http/handlers/admin/production_maps/progress_qr.rs:24`](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L24) `production_map_progress_qr_lookup` · [`src/http/handlers/admin/production_maps/progress_qr.rs:102`](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L102) `production_map_progress_qr_lookup` · [`src/http/handlers/admin/production_maps/progress_qr.rs:137`](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L137) `production_map_progress_qr_lookup` · [`src/core/production_map/progress_session/service_progress.rs:68`](../../../src/core/production_map/progress_session/service_progress.rs#L68) `progress_batch_for_qr`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:69`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69) `adminProgressQrLookup`
- **Saqlash** [`migrations/postgres/0001_mini_erp_foundation.sql:374`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) `mini_progress_batches`
- **Tekshiruv** **ERP** [`old_qr_lookup_returns_backend_effective_route_without_rewriting_the_batch`:73](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L73) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qr.md#br-qr-001) · [Iz](../trace/qr.md#br-qr-001)
- **O‘zgarish ta’siri** [BR-WIP-001](../rules/wip.md#br-wip-001) WIP yo‘lini aniqlash · [BR-RUN-001](../rules/run.md#br-run-001) Start

## BR-QR-002

**QR pasporti** — aynan shu rulon tarixini ko‘rsatish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/progress-qr/report`](../http/part-06.md#api-135)
- **Shart va natija** Map read/manage, admin yoki queue read/manage. Scanned batch, current_batches, lineage_edges va session_resources o‘qiladi. Masterga skan order scope tekshiriladi.
- **Rad va istisno** Split sibling va merge hamkorining boshqa outputlari kirmaydi. Legacy bog‘lanish yo‘q yoki cycle bo‘lsa order yoki umumiy session bilan taxmin qilinmaydi.
- **Ta’sir va saqlanadigan holat** lineage_complete, is_stale va stale_reason qaytadi. Keyingi jonli assignment o‘tmish materialiga dalil emas. 0085 dagi nusxa jadvallar 0092 da olib tashlanadi. Aloqa uchun sessiya va batch payload_json maydonlari asos.
- **ERP** [`src/http/handlers/admin/production_maps/progress_qr.rs:219`](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L219) `production_map_progress_qr_report` · [`src/http/handlers/admin/production_maps/progress_qr.rs:275`](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L275) `production_map_progress_qr_report` · [`src/core/production_map/wip/qr_lineage.rs:51`](../../../src/core/production_map/wip/qr_lineage.rs#L51) `batch_lineage`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:542`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L542) `adminProgressQrReport` · [`lib/src/features/production/logic/progress_qr/passport_builder.dart:4`](../../../../accord_mobile_v2/lib/src/features/production/logic/progress_qr/passport_builder.dart#L4) `ProgressQrPassportLine`
- **Saqlash** [`migrations/postgres/0092_rezka_lineage_payload_cutover.sql:560`](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L560) `mini_order_run_sessions` · [`migrations/postgres/0092_rezka_lineage_payload_cutover.sql:569`](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L569) `mini_progress_batches` · [`migrations/postgres/0092_rezka_lineage_payload_cutover.sql:577`](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L577) `mini_progress_batch_input_links`
- **Tekshiruv** **ERP** [`progress_qr_report_excludes_split_siblings_and_same_order_histories`:88](../../../src/core/production_map/tests/progress_qr_lineage.rs#L88) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qr.md#br-qr-002) · [Iz](../trace/qr.md#br-qr-002)
- **O‘zgarish ta’siri** [BR-WIP-001](../rules/wip.md#br-wip-001) WIP yo‘lini aniqlash · [BR-HISTORY-001](../rules/history.md#br-history-001) Kunlik ish tarixi · [BR-RUN-005](../rules/run.md#br-run-005) Merge

## BR-QR-003

**Rulon qiymatini tuzatish** — o‘lchov va reviziyani muvofiqlashtirish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/progress-qr/correct`](../http/part-06.md#api-132)
- **Shart va natija** Admin, map manage yoki queue read/manage bilan handlerga kiriladi. Worker ref mos yoki store qaytargan 500 lik egalik to‘plamida batch. Waiting, musbat expected_revision, quantity va UOM, reason kerak. PostgreSQL o‘z ref idan tashqari batch yaratilgan vaqtdagi amal qilgan telefon aliasini ham taniydi.
- **Rad va istisno** Remainder, begona, stale, o‘zgarishsiz, oldingi qiymati nol bo‘lmagan waste ni 0 qilish rad. Final frame da tara talabi yo‘qolmasin. Berilgan fizik o‘lchovlar finite va musbat.
- **Ta’sir va saqlanadigan holat** Yangilangan batch javobda. Mos yozilgan Rezka sloti yangilanadi, identity va waste almashtirilmaydi. Correction tarixi alohida. Oldin o‘lchangan diametr, gross, uzunlik va yakuniy tara tushirib qoldirilishi himoyalangan. Eski tarasiz yozuv va aniq nol chiqindi alohida holatlar.
- **ERP** [`src/http/handlers/admin/production_maps/progress_qr.rs:405`](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L405) `production_map_progress_batch_correct` · [`src/core/production_map/progress_session/service_progress_correction.rs:124`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L124) `correct_progress_batch` · [`src/core/production_map/progress_session/service_progress_correction.rs:187`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L187) `validate_progress_batch_correction_input` · [`src/core/production_map/progress_session/service_progress_correction.rs:40`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L40) `correct_recorded_rezka_frame` · [`src/core/production_map/progress_session/service_progress_correction.rs:145`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L145) `correct_progress_batch`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:372`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L372) `adminProgressBatchCorrect`
- **Saqlash** [`migrations/postgres/0047_progress_batch_corrections.sql:18`](../../../migrations/postgres/0047_progress_batch_corrections.sql#L18) `mini_progress_batch_corrections` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:331`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L331) `correct_progress_batch` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:233`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L233) `correct_progress_batch` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:250`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L250) `correct_progress_batch` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:359`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L359) `correct_progress_batch`
- **Tekshiruv** **ERP** [`correction_refreshes_rezka_measurements_without_replacing_slot_identity_or_waste`:257](../../../src/core/production_map/progress_session/service_progress_correction.rs#L257) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/qr.md#br-qr-003) · [Iz](../trace/qr.md#br-qr-003)
- **O‘zgarish ta’siri** [BR-REZKA-002](../rules/rezka.md#br-rezka-002) Kadr yozish · [BR-WIP-006](../rules/wip.md#br-wip-006) Qatlam qoldig‘ini qaytarish · [BR-CALC-001](../rules/calc.md#br-calc-001) Rulon netto va qoldiq · [BR-PADDON-009](../rules/paddon.md#br-paddon-009) Paddon vaznini hisoblash · [BR-HISTORY-002](../rules/history.md#br-history-002) Output statistikasi · [BR-REZKA-003](../rules/rezka.md#br-rezka-003) Og‘ish ogohlantirishi · [BR-ACCESS-010](../rules/access.md#br-access-010) Aparatchi profilini saqlash

## BR-QR-004

**QR qayta chop etish** — avvalgi identity bilan yorliq chiqarish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md), [`werka`](../roles/werka.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/progress-qr/reprint`](../http/part-06.md#api-136)
- **Shart va natija** ERP grantdan keyin master uchun batch.apparatus assigned. Boshqalarda admin workspace manager, Werka, Aparatchi, mos ref yoki haqiqiy training belgisi tarmog‘i bor.
- **Rad va istisno** Master begona apparatda rad. V2 printer tanlanmasa so‘rov bermaydi, local transportda printJob yo‘q bo‘lsa xato.
- **Ta’sir va saqlanadigan holat** Original QR va batch ID uzatiladi. Network va offline chop farqli. Takroriy chop jismoniy nusxani ko‘paytirishi mumkin, yangi output emas.
- **ERP** [`src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs:1`](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L1) `production_map_progress_qr_reprint` · [`src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs:135`](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L135) `principal_can_reprint_progress_batch`
- **V2** [`lib/src/features/production/data/wip_qr_reprint.dart:5`](../../../../accord_mobile_v2/lib/src/features/production/data/wip_qr_reprint.dart#L5) `reprintWipQr` · [`lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:469`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L469) `adminProgressQrReprint`
- **Saqlash** [`src/db/postgres_production_map/order_query/helpers_parts/load_active_order_run_sessions_for_apparatus.rs:50`](../../../src/db/postgres_production_map/order_query/helpers_parts/load_active_order_run_sessions_for_apparatus.rs#L50) `load_progress_batch`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/qr.md#br-qr-004) · [Iz](../trace/qr.md#br-qr-004)
- **O‘zgarish ta’siri** [BR-ACCESS-004](../rules/access.md#br-access-004) Rezka ish maydoni · [BR-QR-002](../rules/qr.md#br-qr-002) QR pasporti

## BR-QR-005

**Skan uchun boshlang‘ich ma’lumot** — Start oldidan ruxsat va resurslarni o‘qish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md), [`material_taminotchi`](../roles/material_taminotchi.md), [`qolipchi`](../roles/qolipchi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/order-scan-bootstrap`](../http/part-05.md#api-110)
- **Shart va natija** BOOTSTRAP_CAPABILITIES dan biri, kerakli scope va control. Material va qolip bo‘limlari faqat so‘ralganida o‘z ruxsati bilan o‘qiladi.
- **Rad va istisno** Training yoki buzilgan query rad. 4 MiB bo‘lim chegarasi, 2 snapshot urinish, 10 soniyada timeout 503. Qayta o‘qishda vakolat ham tekshiriladi.
- **Ta’sir va saqlanadigan holat** no-store. Production revision ombor va qolipning yagona transaction versiyasi emas. Start hamma resursni qayta tekshiradi.
- **ERP** [`src/http/handlers/admin/production_maps/order_scan_bootstrap.rs:13`](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L13) `SECTION_BODY_LIMIT` · [`src/http/handlers/admin/production_maps/order_scan_bootstrap.rs:48`](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L48) `production_map_order_scan_bootstrap` · [`src/http/handlers/admin/production_maps/order_scan_bootstrap.rs:387`](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L387) `authorization_scope` · [`src/http/handlers/admin/production_maps/queue_actions.rs:171`](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L171) `production_map_queue_action`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_order_scan_bootstrap.dart:364`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_scan_bootstrap.dart#L364) `adminOrderScanBootstrap`
- **Tekshiruv** **ERP** [`bootstrap_matches_three_legacy_requests_and_reports_cold_warm_bytes_without_writes`:604](../../../tests/order_scan_bootstrap.rs#L604) · o‘tdi [E01](../test-runs.md#e01). [Testlar va yetishmagan ssenariy](../coverage/qr.md#br-qr-005) · [Iz](../trace/qr.md#br-qr-005)
- **O‘zgarish ta’siri** [BR-RUN-001](../rules/run.md#br-run-001) Start · [BR-MATERIAL-001](../rules/material.md#br-material-001) Start materialini tekshirish · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish
