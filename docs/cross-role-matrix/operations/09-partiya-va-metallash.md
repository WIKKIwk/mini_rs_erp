# Partiya va metallash

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [GScale katalogi, RPS siklini ochish va yangilash](../operations/09-partiya-va-metallash.md#batch) | 30 | 5 | 22 | 3 | 0 | 0 | 5 |
| [Tarozidan chop, mijoz tasdig‘i va yopish](../operations/09-partiya-va-metallash.md#print) | 31 | 1 | 24 | 6 | 0 | 0 | 1 |
| [Partiyasiz QR kirimi va yangi stock](../operations/09-partiya-va-metallash.md#qrin) | 11 | 4 | 2 | 5 | 0 | 0 | 4 |
| [Metallash, qayta skan va tarix](../operations/09-partiya-va-metallash.md#metal) | 15 | 4 | 8 | 3 | 0 | 0 | 4 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## BATCH

### GScale katalogi, RPS siklini ochish va yangilash

**Flutter va state** · [`_startRsBatchFromSelection` · gscale_mobile_app__OperatorDashboardPageState_methods_03.dart:600](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_03.dart#L600) · [`_saveBatchContextEdit` · gscale_mobile_app__OperatorDashboardPageState_methods_02.dart:187](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_02.dart#L187) · [`_refreshRsBatchState` · gscale_mobile_app__OperatorDashboardPageState_methods_01.dart:556](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart#L556) · [`gscaleMaterialTasks` · mobile_api_gscale_declarations_part_01.dart:5](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L5) · [`gscaleItemsPage` · mobile_api_gscale_declarations_part_01.dart:28](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L28) · [`gscaleRpsBatchStart` · mobile_api_gscale_declarations_part_01.dart:76](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L76) · [`gscaleRpsBatchUpdate` · mobile_api_gscale_declarations_part_01.dart:83](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L83) · [`gscaleItemsPage` · mobile_api_gscale_declarations_part_01.dart:46](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L46) · [`gscaleMaterialTasks` · mobile_api_gscale_declarations_part_01.dart:10](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L10) · [`gscaleRpsBatchState` · mobile_api_gscale_declarations_part_01.dart:122](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L122)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/gscale/items` · `POST /v1/mobile/gscale/material-tasks` · `POST /v1/mobile/rps/batch/start` · `GET /v1/mobile/rps/batch/state` · `POST /v1/mobile/rps/batch/update`

**Router** · [`routes` · core.rs:260](../../../src/http/router/mobile/core.rs#L260) · [`routes` · core.rs:261](../../../src/http/router/mobile/core.rs#L261) · [`routes` · core.rs:270](../../../src/http/router/mobile/core.rs#L270) · [`routes` · core.rs:271](../../../src/http/router/mobile/core.rs#L271) · [`routes` · core.rs:272](../../../src/http/router/mobile/core.rs#L272)

**Ruxsat** · rps.batch.manage. BatchOwner kaliti role va ref, ref bo‘sh bo‘lsa phone yoki display_name. Joriy batch_id va revision mos bo‘lishi shart.  P uchun item guruhi, order materiali, apparat va berilgan ombor. T uchun QR yo‘lida haqiqiy, chiqindi yoki guruh bo‘lmagan ombor.

**ERP, domen va saqlash** · [`from_principal` · service.rs:259](../../../src/core/rps_batch/service.rs#L259) · [`authenticated_principal` · rps_batch.rs:376](../../../src/http/handlers/rps_batch.rs#L376) · [`require_material_warehouse_access` · gscale.rs:363](../../../src/http/handlers/gscale.rs#L363) · [`normalize_material_batch_update_item` · material_catalog.rs:66](../../../src/http/handlers/material_catalog.rs#L66) · [`authz_catalog` · authz_catalog.rs:322](../../../src/core/authz_catalog.rs#L322) · [`material_tasks` · gscale.rs:21](../../../src/http/handlers/gscale.rs#L21) · [`items` · gscale.rs:77](../../../src/http/handlers/gscale.rs#L77) · [`gscale_items_for_tayyorlov` · gscale.rs:298](../../../src/http/handlers/gscale.rs#L298) · [`receipt_order_assignment` · material_catalog.rs:117](../../../src/http/handlers/material_catalog.rs#L117) · [`authz_catalog` · authz_catalog.rs:334](../../../src/core/authz_catalog.rs#L334) · [`start` · rps_batch.rs:20](../../../src/http/handlers/rps_batch.rs#L20) · [`require_material_warehouse_access` · rps_batch.rs:330](../../../src/http/handlers/rps_batch.rs#L330) · [`require_dimensions` · material_catalog.rs:180](../../../src/http/handlers/material_catalog.rs#L180) · [`start` · service.rs:33](../../../src/core/rps_batch/service.rs#L33) · [`normalize_start` · service.rs:274](../../../src/core/rps_batch/service.rs#L274) · [`new_batch_code` · models.rs:195](../../../src/core/rps_batch/models.rs#L195) · [`update` · rps_batch.rs:66](../../../src/http/handlers/rps_batch.rs#L66) · [`normalize_material_batch_update_item` · material_catalog.rs:56](../../../src/http/handlers/material_catalog.rs#L56) · [`preserve_preparation_formula` · material_catalog.rs:99](../../../src/http/handlers/material_catalog.rs#L99) · [`update` · service.rs:68](../../../src/core/rps_batch/service.rs#L68) · [`normalize_tare` · service.rs:354](../../../src/core/rps_batch/service.rs#L354) · [`validate_update_context` · request_validation.rs:38](../../../src/core/rps_batch/service_parts/request_validation.rs#L38) · [`reserve_batch_identity` · postgres_rps_batch.rs:247](../../../src/db/postgres_rps_batch.rs#L247) · [`put` · postgres_rps_batch.rs:33](../../../src/db/postgres_rps_batch.rs#L33)

**Yaqin testlar** · [`material_tasks_reads_window_once_with_user_group_scope` · order_materials.rs:203](../../../src/http/gscale_route_tests/order_materials.rs#L203) · [`material_tasks_rejects_other_roles` · order_materials.rs:222](../../../src/http/gscale_route_tests/order_materials.rs#L222) · [`material_taminotchi_gscale_items_include_child_groups_from_assigned_parent` · material_receipt.rs:270](../../../src/http/gscale_route_tests/material_receipt.rs#L270) · [`test · material taminotchi always uses dimension-aware catalog` · gscale_catalog_test.dart:90](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L90) · [`test · tayyorlov masteri always uses responsibility-scoped catalog` · gscale_catalog_test.dart:107](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L107) · [`tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination` · rps_batch.rs:18](../../../src/http/gscale_route_tests/rps_batch.rs#L18) · [`rps_batch_start_rejects_overwriting_active_cycle` · rps_batch.rs:669](../../../src/http/gscale_route_tests/rps_batch.rs#L669) · [`rps_batch_start_requires_positive_material_length` · rps_batch.rs:1032](../../../src/http/gscale_route_tests/rps_batch.rs#L1032) · [`material_taminotchi_rps_batch_start_requires_roll_dimensions` · rps_batch.rs:1116](../../../src/http/gscale_route_tests/rps_batch.rs#L1116) · [`lmdb_batch_store_rejects_batch_code_reuse` · store_tests.rs:72](../../../src/core/rps_batch/store_tests.rs#L72) · [`test · HTTP 409 refresh preserves the other-order conflict message` · material_receipt_batch_order_test.dart:435](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L435) · [`material_taminotchi_updates_active_batch_context_in_place` · rps_batch.rs:156](../../../src/http/gscale_route_tests/rps_batch.rs#L156) · [`batch_recipe_is_retained_and_cannot_follow_another_order_or_material` · material_catalog.rs:221](../../../src/http/handlers/material_catalog.rs#L221) · [`test · order picker stays locked until state resolves and while active` · material_receipt_batch_order_test.dart:73](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L73) · [`test · a result from an already open order sheet is ignored once locked` · material_receipt_batch_order_test.dart:117](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L117)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · actor, batch, revision, EPC, metallash va kirim qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-BATCH-001](../operations/09-partiya-va-metallash.md#cr-batch-001) | P1 → T1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-BATCH-002](../operations/09-partiya-va-metallash.md#cr-batch-002) | P1 → T1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-BATCH-003](../operations/09-partiya-va-metallash.md#cr-batch-003) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-BATCH-004](../operations/09-partiya-va-metallash.md#cr-batch-004) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-BATCH-005](../operations/09-partiya-va-metallash.md#cr-batch-005) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-BATCH-006](../operations/09-partiya-va-metallash.md#cr-batch-006) | P1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-007](../operations/09-partiya-va-metallash.md#cr-batch-007) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-008](../operations/09-partiya-va-metallash.md#cr-batch-008) | G1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-009](../operations/09-partiya-va-metallash.md#cr-batch-009) | D1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-010](../operations/09-partiya-va-metallash.md#cr-batch-010) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-011](../operations/09-partiya-va-metallash.md#cr-batch-011) | P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-012](../operations/09-partiya-va-metallash.md#cr-batch-012) | P1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-013](../operations/09-partiya-va-metallash.md#cr-batch-013) | P1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-014](../operations/09-partiya-va-metallash.md#cr-batch-014) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-015](../operations/09-partiya-va-metallash.md#cr-batch-015) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-016](../operations/09-partiya-va-metallash.md#cr-batch-016) | T1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-017](../operations/09-partiya-va-metallash.md#cr-batch-017) | T1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-018](../operations/09-partiya-va-metallash.md#cr-batch-018) | D1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-019](../operations/09-partiya-va-metallash.md#cr-batch-019) | D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-020](../operations/09-partiya-va-metallash.md#cr-batch-020) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-021](../operations/09-partiya-va-metallash.md#cr-batch-021) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-022](../operations/09-partiya-va-metallash.md#cr-batch-022) | G1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-023](../operations/09-partiya-va-metallash.md#cr-batch-023) | G1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-024](../operations/09-partiya-va-metallash.md#cr-batch-024) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-025](../operations/09-partiya-va-metallash.md#cr-batch-025) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-026](../operations/09-partiya-va-metallash.md#cr-batch-026) | P1 → P2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-027](../operations/09-partiya-va-metallash.md#cr-batch-027) | T1 → T2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BATCH-028](../operations/09-partiya-va-metallash.md#cr-batch-028) | P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BATCH-029](../operations/09-partiya-va-metallash.md#cr-batch-029) | P1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BATCH-030](../operations/09-partiya-va-metallash.md#cr-batch-030) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-BATCH-001

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. P1 ga berilgan haqiqiy Other W. T1 QR partiya ochadi.

**When** tayyorlov_masteri#1 o‘z profilida batch ochadi.

**Then** Boshqa profil omboriga tayyorlov yetkazishi mumkin. Faol cycle yoziladi. Tare, item, o‘lchov va order_assignment shu egaga bog‘liq. Ustidan ikkinchi start o‘tmaydi. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#batch).

Aniq dalil — [`tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination` · rps_batch.rs:18](../../../src/http/gscale_route_tests/rps_batch.rs#L18). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-BATCH-002

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Manzil Missing W.

**When** tayyorlov_masteri#1 o‘z profilida batch ochadi.

**Then** T ham mavjud bo‘lmagan omborni tanlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#batch).

Aniq dalil — [`tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination` · rps_batch.rs:24](../../../src/http/gscale_route_tests/rps_batch.rs#L24). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-BATCH-003

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Berilgan warehouse va kerakli katalog o‘lchamlari bilan.

**When** material_taminotchi#1 o‘z profilida batch ochadi.

**Then** Faol cycle yoziladi. Tare, item, o‘lchov va order_assignment shu egaga bog‘liq. Ustidan ikkinchi start o‘tmaydi. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#batch).

Aniq dalil — [`material_taminotchi_rps_batch_start_allows_assigned_warehouse` · rps_batch.rs:1059](../../../src/http/gscale_route_tests/rps_batch.rs#L1059). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-BATCH-004

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Rulon uchun kerakli o‘lchovlar yo‘q.

**When** material_taminotchi#1 o‘z profilida batch ochadi.

**Then** Kirimga tayyor emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#batch).

Aniq dalil — [`material_taminotchi_rps_batch_start_requires_roll_dimensions` · rps_batch.rs:1116](../../../src/http/gscale_route_tests/rps_batch.rs#L1116). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-BATCH-005

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Faol cycle, joriy revision, bir xil id.

**When** material_taminotchi#1 batch parametrlarini o‘zgartiradi.

**Then** Yangilanish o‘sha cycle da. Yangi revision, o‘sha partiya. Eski print konteksti rad etilsin. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#batch).

Aniq dalil — [`material_taminotchi_updates_active_batch_context_in_place` · rps_batch.rs:156](../../../src/http/gscale_route_tests/rps_batch.rs#L156). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-BATCH-006

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** material_taminotchi#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_start_rejects_overwriting_active_cycle` · rps_batch.rs:669](../../../src/http/gscale_route_tests/rps_batch.rs#L669).

#### CR-BATCH-007

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** tayyorlov_masteri#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_start_rejects_overwriting_active_cycle` · rps_batch.rs:669](../../../src/http/gscale_route_tests/rps_batch.rs#L669).

#### CR-BATCH-008

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** brigader#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_start_rejects_overwriting_active_cycle` · rps_batch.rs:669](../../../src/http/gscale_route_tests/rps_batch.rs#L669).

#### CR-BATCH-009

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** admin#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_start_rejects_overwriting_active_cycle` · rps_batch.rs:669](../../../src/http/gscale_route_tests/rps_batch.rs#L669).

#### CR-BATCH-010

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#2 da mos cycle yo‘q.

**When** material_taminotchi#2 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-011

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#1 da mos cycle yo‘q.

**When** tayyorlov_masteri#1 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-012

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#1 da mos cycle yo‘q.

**When** admin#1 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-013

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#1 da mos cycle yo‘q.

**When** brigader#1 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-014

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#1 da mos cycle yo‘q.

**When** material_taminotchi#1 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-015

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#2 da mos cycle yo‘q.

**When** tayyorlov_masteri#2 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-016

**tayyorlov_masteri#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#1 da mos cycle yo‘q.

**When** admin#1 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-017

**tayyorlov_masteri#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#1 da mos cycle yo‘q.

**When** brigader#1 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-018

**admin#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#1 da mos cycle yo‘q.

**When** material_taminotchi#1 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-019

**admin#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#1 da mos cycle yo‘q.

**When** tayyorlov_masteri#1 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-020

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#2 da mos cycle yo‘q.

**When** admin#2 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-021

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#1 da mos cycle yo‘q.

**When** brigader#1 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-022

**brigader#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#1 da mos cycle yo‘q.

**When** material_taminotchi#1 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-023

**brigader#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#1 da mos cycle yo‘q.

**When** tayyorlov_masteri#1 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-024

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#1 da mos cycle yo‘q.

**When** admin#1 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-025

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#2 da mos cycle yo‘q.

**When** brigader#2 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-BATCH-026

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. O‘z katalogi va manziliga ruxsat, boshqa ref da active yo‘q.

**When** material_taminotchi#2 o‘z profilida batch ochadi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Oldingi owner ning sikli to‘siq emas. Faol cycle yoziladi. Tare, item, o‘lchov va order_assignment shu egaga bog‘liq. Ustidan ikkinchi start o‘tmaydi. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P2.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45).

#### CR-BATCH-027

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. O‘z katalogi va manziliga ruxsat, boshqa ref da active yo‘q.

**When** tayyorlov_masteri#2 o‘z profilida batch ochadi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Oldingi owner ning sikli to‘siq emas. Faol cycle yoziladi. Tare, item, o‘lchov va order_assignment shu egaga bog‘liq. Ustidan ikkinchi start o‘tmaydi. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal T2.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45).

#### CR-BATCH-028

**material_taminotchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Oddiy operator yoki ishchi, alohida batch vakolati yo‘q.

**When** aparatchi#1 o‘z profilida batch ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`material_tasks_reads_window_once_with_user_group_scope` · order_materials.rs:203](../../../src/http/gscale_route_tests/order_materials.rs#L203) · [`material_tasks_rejects_other_roles` · order_materials.rs:222](../../../src/http/gscale_route_tests/order_materials.rs#L222). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BATCH-029

**material_taminotchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Oddiy operator yoki ishchi, alohida batch vakolati yo‘q.

**When** rezka_master#1 o‘z profilida batch ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`material_tasks_reads_window_once_with_user_group_scope` · order_materials.rs:203](../../../src/http/gscale_route_tests/order_materials.rs#L203) · [`material_tasks_rejects_other_roles` · order_materials.rs:222](../../../src/http/gscale_route_tests/order_materials.rs#L222). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BATCH-030

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Oddiy operator yoki ishchi, alohida batch vakolati yo‘q.

**When** tayyorlov_ishchisi#1 o‘z profilida batch ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#batch).

Yaqin test — [`material_tasks_reads_window_once_with_user_group_scope` · order_materials.rs:203](../../../src/http/gscale_route_tests/order_materials.rs#L203) · [`material_tasks_rejects_other_roles` · order_materials.rs:222](../../../src/http/gscale_route_tests/order_materials.rs#L222). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PRINT

### Tarozidan chop, mijoz tasdig‘i va yopish

**Flutter va state** · [`_printActiveRsBatch` · gscale_mobile_app__OperatorDashboardPageState_methods_04.dart:54](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L54) · [`_printActiveRsBatch` · gscale_mobile_app__OperatorDashboardPageState_methods_04.dart:69](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L69) · [`_printActiveRsBatch` · gscale_mobile_app__OperatorDashboardPageState_methods_04.dart:88](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L88) · [`_stopRsBatch` · gscale_mobile_app__OperatorDashboardPageState_methods_02.dart:25](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_02.dart#L25) · [`gscaleRpsBatchPrint` · mobile_api_gscale_declarations_part_01.dart:187](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L187) · [`gscaleRpsBatchClientPrintPrepare` · mobile_api_gscale_declarations_part_01.dart:194](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L194) · [`gscaleRpsBatchClientPrintConfirm` · mobile_api_gscale_declarations_part_01.dart:204](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L204) · [`gscaleRpsBatchHistory` · mobile_api_gscale_declarations_part_01.dart:143](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L143) · [`gscaleRpsBatchStop` · mobile_api_gscale_declarations_part_01.dart:180](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L180) · [`autoBatchPrintKey` · gscale_mobile_app_helpers_part_07.dart:4](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app_helpers_part_07.dart#L4) · [`shouldTriggerAutoBatchPrint` · gscale_mobile_app_helpers_part_07.dart:21](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app_helpers_part_07.dart#L21) · [`_maybeAutoPrintStableBatch` · gscale_mobile_app__OperatorDashboardPageState_methods_04.dart:181](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L181) · [`gscaleRpsBatchClientPrintPrepare` · mobile_api_gscale_declarations_part_01.dart:198](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L198) · [`gscaleRpsBatchClientPrintConfirm` · mobile_api_gscale_declarations_part_01.dart:209](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L209) · [`gscaleRpsBatchHistory` · mobile_api_gscale_declarations_part_01.dart:148](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L148) · [`gscaleRpsBatchState` · mobile_api_gscale_declarations_part_01.dart:122](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L122)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm` · `POST /v1/mobile/rps/batch/stop` · `GET /v1/mobile/rps/batch/history` · `GET /v1/mobile/rps/batch/state`

**Router** · [`routes` · core.rs:275](../../../src/http/router/mobile/core.rs#L275) · [`routes` · core.rs:277](../../../src/http/router/mobile/core.rs#L277) · [`routes` · core.rs:281](../../../src/http/router/mobile/core.rs#L281) · [`routes` · core.rs:274](../../../src/http/router/mobile/core.rs#L274) · [`routes` · core.rs:273](../../../src/http/router/mobile/core.rs#L273) · [`routes` · core.rs:271](../../../src/http/router/mobile/core.rs#L271)

**Ruxsat** · rps.batch.manage. BatchOwner kaliti role va ref, ref bo‘sh bo‘lsa phone yoki display_name. Joriy batch_id va revision mos bo‘lishi shart.  Print kontekstida item va warehouse ham tekshiriladi. Print lifecycle read lock, stop esa write lock oladi.

**ERP, domen va saqlash** · [`attach_actor` · rps_batch.rs:321](../../../src/http/handlers/rps_batch.rs#L321) · [`material_receipt_request` · service.rs:221](../../../src/core/rps_batch/service.rs#L221) · [`validate_print_context` · request_validation.rs:53](../../../src/core/rps_batch/service_parts/request_validation.rs#L53) · [`stop` · service.rs:91](../../../src/core/rps_batch/service.rs#L91) · [`record_print` · service.rs:191](../../../src/core/rps_batch/service.rs#L191) · [`complete` · postgres_rps_batch.rs:49](../../../src/db/postgres_rps_batch.rs#L49) · [`stop` · rps_batch.rs:136](../../../src/http/handlers/rps_batch.rs#L136) · [`stop` · rps_batch.rs:169](../../../src/http/handlers/rps_batch.rs#L169) · [`record_print` · service.rs:179](../../../src/core/rps_batch/service.rs#L179) · [`print_material_receipt_driver_once_job_strict` · print.rs:259](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L259) · [`client_print_prepare` · rps_batch.rs:199](../../../src/http/handlers/rps_batch.rs#L199) · [`client_print_confirm` · rps_batch.rs:233](../../../src/http/handlers/rps_batch.rs#L233) · [`prepare_material_receipt_client_print` · print.rs:43](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L43) · [`confirm_material_receipt_client_print` · print.rs:61](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L61) · [`record_confirmed_material_receipt` · recording.rs:35](../../../crates/mini_rs_gscale_domain/src/service/recording.rs#L35) · [`validate_existing_receipt` · recording.rs:94](../../../crates/mini_rs_gscale_domain/src/service/recording.rs#L94) · [`record_print` · service.rs:193](../../../src/core/rps_batch/service.rs#L193) · [`history` · rps_batch.rs:93](../../../src/http/handlers/rps_batch.rs#L93) · [`stop` · rps_batch.rs:113](../../../src/http/handlers/rps_batch.rs#L113) · [`fail_batch` · service.rs:152](../../../src/core/rps_batch/service.rs#L152) · [`validate_stop_context` · request_validation.rs:19](../../../src/core/rps_batch/service_parts/request_validation.rs#L19) · [`complete` · store.rs:359](../../../src/core/rps_batch/store.rs#L359) · [`submit_stock_entry_draft` · postgres_gscale_receipt_store.rs:104](../../../src/db/postgres_gscale_receipt_store.rs#L104)

**Yaqin testlar** · [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288) · [`rps_batch_duplicate_count_records_distinct_products_and_epcs` · rps_batch.rs:476](../../../src/http/gscale_route_tests/rps_batch.rs#L476) · [`rps_batch_print_waits_for_receipt_submit_before_success` · rps_batch.rs:700](../../../src/http/gscale_route_tests/rps_batch.rs#L700) · [`rps_batch_print_failure_is_returned_and_stops_the_batch` · rps_batch.rs:842](../../../src/http/gscale_route_tests/rps_batch.rs#L842) · [`test · batch changes retain their payloads and print decodes a receipt` · gscale_batch_endpoints_test.dart:53](../../../../accord_mobile_v2/test/gscale_batch_endpoints_test.dart#L53) · [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574) · [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45) · [`rps_batch_stop_waits_for_in_flight_print_and_then_closes_exact_batch` · rps_batch.rs:766](../../../src/http/gscale_route_tests/rps_batch.rs#L766) · [`lmdb_batch_store_completes_and_lists_history` · store_tests.rs:45](../../../src/core/rps_batch/store_tests.rs#L45) · [`test · live monitor does not resurrect stopped RS batch session` · gscale_material_receipt_print_test_cases_resplit_part_04.dart:335](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_04.dart#L335) · [`test · auto batch print triggers once per stable scale reading` · gscale_material_receipt_print_test_cases_resplit_part_05.dart:102](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart#L102)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · actor, batch, revision, EPC, metallash va kirim qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PRINT-001](../operations/09-partiya-va-metallash.md#cr-print-001) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PRINT-002](../operations/09-partiya-va-metallash.md#cr-print-002) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-003](../operations/09-partiya-va-metallash.md#cr-print-003) | P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-004](../operations/09-partiya-va-metallash.md#cr-print-004) | P1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-005](../operations/09-partiya-va-metallash.md#cr-print-005) | P1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-006](../operations/09-partiya-va-metallash.md#cr-print-006) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-007](../operations/09-partiya-va-metallash.md#cr-print-007) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-008](../operations/09-partiya-va-metallash.md#cr-print-008) | T1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-009](../operations/09-partiya-va-metallash.md#cr-print-009) | T1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-010](../operations/09-partiya-va-metallash.md#cr-print-010) | D1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-011](../operations/09-partiya-va-metallash.md#cr-print-011) | D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-012](../operations/09-partiya-va-metallash.md#cr-print-012) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-013](../operations/09-partiya-va-metallash.md#cr-print-013) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-014](../operations/09-partiya-va-metallash.md#cr-print-014) | G1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-015](../operations/09-partiya-va-metallash.md#cr-print-015) | G1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-016](../operations/09-partiya-va-metallash.md#cr-print-016) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-017](../operations/09-partiya-va-metallash.md#cr-print-017) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-018](../operations/09-partiya-va-metallash.md#cr-print-018) | P1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-019](../operations/09-partiya-va-metallash.md#cr-print-019) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-020](../operations/09-partiya-va-metallash.md#cr-print-020) | P1 → P1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-021](../operations/09-partiya-va-metallash.md#cr-print-021) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-022](../operations/09-partiya-va-metallash.md#cr-print-022) | P1 → P1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-023](../operations/09-partiya-va-metallash.md#cr-print-023) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-024](../operations/09-partiya-va-metallash.md#cr-print-024) | P1 → P2 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRINT-025](../operations/09-partiya-va-metallash.md#cr-print-025) | T1 → T2 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRINT-026](../operations/09-partiya-va-metallash.md#cr-print-026) | P1 → T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRINT-027](../operations/09-partiya-va-metallash.md#cr-print-027) | T1 → P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRINT-028](../operations/09-partiya-va-metallash.md#cr-print-028) | P1 → P1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-029](../operations/09-partiya-va-metallash.md#cr-print-029) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRINT-030](../operations/09-partiya-va-metallash.md#cr-print-030) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRINT-031](../operations/09-partiya-va-metallash.md#cr-print-031) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PRINT-001

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Bir nechta product va yorliq.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Mustaqil rulonlarga turli EPC beriladi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#print).

Aniq dalil — [`rps_batch_duplicate_count_records_distinct_products_and_epcs` · rps_batch.rs:476](../../../src/http/gscale_route_tests/rps_batch.rs#L476). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-PRINT-002

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-003

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-004

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-005

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-006

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-007

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-008

**tayyorlov_masteri#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-009

**tayyorlov_masteri#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-010

**admin#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-011

**admin#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-012

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-013

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-014

**brigader#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-015

**brigader#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-016

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-017

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-018

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Item, revision yoki warehouse avvalgidek emas.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Chop boshlanmasidan oldin conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-PRINT-019

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Item, revision yoki warehouse avvalgidek emas.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Chop boshlanmasidan oldin conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288).

#### CR-PRINT-020

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Prepare dan so‘ng joriy owner o‘zgarmadi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Tasdiq qayta kontekstni tekshiradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-021

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Prepare dan so‘ng joriy owner o‘zgarmadi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Tasdiq qayta kontekstni tekshiradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_client_print_prepares_then_confirms_without_driver` · rps_batch.rs:574](../../../src/http/gscale_route_tests/rps_batch.rs#L574).

#### CR-PRINT-022

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Chop davomida ayni egadan stop keldi.

**When** material_taminotchi#1 aynan shu batchni to‘xtatadi.

**Then** Avval chop tugaydi, keyin mos partiya yopiladi. active=false va history. Stale kontekst yangi batchni yopmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/stop`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_stop_waits_for_in_flight_print_and_then_closes_exact_batch` · rps_batch.rs:766](../../../src/http/gscale_route_tests/rps_batch.rs#L766).

#### CR-PRINT-023

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Chop davomida ayni egadan stop keldi.

**When** tayyorlov_masteri#1 aynan shu batchni to‘xtatadi.

**Then** Avval chop tugaydi, keyin mos partiya yopiladi. active=false va history. Stale kontekst yangi batchni yopmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/rps/batch/stop`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_stop_waits_for_in_flight_print_and_then_closes_exact_batch` · rps_batch.rs:766](../../../src/http/gscale_route_tests/rps_batch.rs#L766).

#### CR-PRINT-024

**material_taminotchi#1 → material_taminotchi#2 → material_taminotchi#1** · P0 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRINT-025

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRINT-026

**material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRINT-027

**tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_start_state_stop_is_persisted_by_rs` · rps_batch.rs:45](../../../src/http/gscale_route_tests/rps_batch.rs#L45). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRINT-028

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Printer yoki receipt submit xatosi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Xatoga qarab fail_batch va late error yo‘li. Bosilgan qog‘ozni DB rollback qaytara olmaydi. Xato qaytarilishi, aynan tegishli batch holati va qisman chop etilgan EPC lar yarashtirilsin. Ko‘r-ko‘rona qayta kirim qilinmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_print_failure_is_returned_and_stops_the_batch` · rps_batch.rs:842](../../../src/http/gscale_route_tests/rps_batch.rs#L842).

#### CR-PRINT-029

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Printer yoki receipt submit xatosi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Xatoga qarab fail_batch va late error yo‘li. Bosilgan qog‘ozni DB rollback qaytara olmaydi. Xato qaytarilishi, aynan tegishli batch holati va qisman chop etilgan EPC lar yarashtirilsin. Ko‘r-ko‘rona qayta kirim qilinmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_print_failure_is_returned_and_stops_the_batch` · rps_batch.rs:842](../../../src/http/gscale_route_tests/rps_batch.rs#L842).

#### CR-PRINT-030

**admin#1 → admin#1** · P0 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Admin yoki brigaderning o‘z profiliga ruxsatli faol batch mavjud bo‘lgan holat.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Role/ref va batch revision birga tekshiriladi. Ruxsat yetmasa printerga topshiriq bormasligi kerak. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288) · [`rps_batch_duplicate_count_records_distinct_products_and_epcs` · rps_batch.rs:476](../../../src/http/gscale_route_tests/rps_batch.rs#L476). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRINT-031

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Admin yoki brigaderning o‘z profiliga ruxsatli faol batch mavjud bo‘lgan holat.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Role/ref va batch revision birga tekshiriladi. Ruxsat yetmasa printerga topshiriq bormasligi kerak. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/rps/batch/print` · `POST /v1/mobile/rps/batch/client-print/prepare` · `POST /v1/mobile/rps/batch/client-print/confirm`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#print).

Yaqin test — [`rps_batch_rejects_stale_print_context_before_any_side_effect` · rps_batch.rs:288](../../../src/http/gscale_route_tests/rps_batch.rs#L288) · [`rps_batch_duplicate_count_records_distinct_products_and_epcs` · rps_batch.rs:476](../../../src/http/gscale_route_tests/rps_batch.rs#L476). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## QRIN

### Partiyasiz QR kirimi va yangi stock

**Flutter va state** · [`_startRsBatchFromSelection` · gscale_mobile_app__OperatorDashboardPageState_methods_03.dart:600](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_03.dart#L600) · [`gscaleMaterialTasks` · mobile_api_gscale_declarations_part_01.dart:5](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L5) · [`gscaleItemsPage` · mobile_api_gscale_declarations_part_01.dart:28](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L28) · [`gscaleItemsPage` · mobile_api_gscale_declarations_part_01.dart:46](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L46) · [`gscaleMaterialTasks` · mobile_api_gscale_declarations_part_01.dart:10](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L10) · [`MobileApiAdminRawMaterialsAstPart02` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:91](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L91)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/gscale/material-receipt/print` · `GET /v1/mobile/gscale/items` · `POST /v1/mobile/gscale/material-tasks` · `GET /v1/mobile/admin/raw-material-assignments/candidates`

**Router** · [`routes` · core.rs:263](../../../src/http/router/mobile/core.rs#L263) · [`routes` · core.rs:260](../../../src/http/router/mobile/core.rs#L260) · [`routes` · core.rs:261](../../../src/http/router/mobile/core.rs#L261) · [`material_routes` · material.rs:32](../../../src/http/router/mobile/admin_route_parts/material.rs#L32)

**Ruxsat** · gscale.print. P va T ombor qoidalari farqlanadi. T uchun QR chop yo‘lida mavjud oddiy manzilni tekshiradi.

**ERP, domen va saqlash** · [`require_material_warehouse_access` · gscale.rs:363](../../../src/http/handlers/gscale.rs#L363) · [`create_material_receipt_draft` · postgres_gscale_receipt_store.rs:93](../../../src/db/postgres_gscale_receipt_store.rs#L93) · [`material_receipt_print` · gscale.rs:327](../../../src/http/handlers/gscale.rs#L327) · [`print_material_receipt_driver_first_with_late_error` · print.rs:158](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L158) · [`record_parallel_material_receipt_inner` · recording.rs:125](../../../crates/mini_rs_gscale_domain/src/service/recording.rs#L125) · [`authz_catalog` · authz_catalog.rs:322](../../../src/core/authz_catalog.rs#L322) · [`material_tasks` · gscale.rs:21](../../../src/http/handlers/gscale.rs#L21) · [`items` · gscale.rs:77](../../../src/http/handlers/gscale.rs#L77) · [`gscale_items_for_tayyorlov` · gscale.rs:298](../../../src/http/handlers/gscale.rs#L298) · [`receipt_order_assignment` · material_catalog.rs:117](../../../src/http/handlers/material_catalog.rs#L117) · [`submit_stock_entry_draft` · postgres_gscale_receipt_store.rs:104](../../../src/db/postgres_gscale_receipt_store.rs#L104) · [`raw_material_assignment_candidates` · raw_material_assignments.rs:296](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L296) · [`raw_material_assignment_candidates` · raw_material_assignments.rs:298](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L298) · [`raw_material_assignment_candidates` · raw_material_assignments.rs:335](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L335) · [`material_scoped_raw_material_stock` · raw_materials_history.rs:72](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L72)

**Yaqin testlar** · [`material_receipt_print_uses_parallel_driver_first_flow` · material_receipt.rs:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) · [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101) · [`material_taminotchi_direct_receipt_requires_catalog_dimensions` · material_receipt.rs:320](../../../src/http/gscale_route_tests/material_receipt.rs#L320) · [`driver_first_starts_draft_before_slow_driver_finishes_and_submits_after_print_success` · service_tests.rs:153](../../../crates/mini_rs_gscale_domain/src/service_tests.rs#L153) · [`material_tasks_reads_window_once_with_user_group_scope` · order_materials.rs:203](../../../src/http/gscale_route_tests/order_materials.rs#L203) · [`material_tasks_rejects_other_roles` · order_materials.rs:222](../../../src/http/gscale_route_tests/order_materials.rs#L222) · [`material_taminotchi_gscale_items_include_child_groups_from_assigned_parent` · material_receipt.rs:270](../../../src/http/gscale_route_tests/material_receipt.rs#L270) · [`test · material taminotchi always uses dimension-aware catalog` · gscale_catalog_test.dart:90](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L90) · [`test · tayyorlov masteri always uses responsibility-scoped catalog` · gscale_catalog_test.dart:107](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L107)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Rulonni order va apparatga bog‘lash](../operations/08-material-topshirish.md#link)

**Obyektlar** · actor, batch, revision, EPC, metallash va kirim qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-QRIN-001](../operations/09-partiya-va-metallash.md#cr-qrin-001) | P1 → T1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-QRIN-002](../operations/09-partiya-va-metallash.md#cr-qrin-002) | P1 → T1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-QRIN-003](../operations/09-partiya-va-metallash.md#cr-qrin-003) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-QRIN-004](../operations/09-partiya-va-metallash.md#cr-qrin-004) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-QRIN-005](../operations/09-partiya-va-metallash.md#cr-qrin-005) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QRIN-006](../operations/09-partiya-va-metallash.md#cr-qrin-006) | T1 → P2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QRIN-007](../operations/09-partiya-va-metallash.md#cr-qrin-007) | P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QRIN-008](../operations/09-partiya-va-metallash.md#cr-qrin-008) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QRIN-009](../operations/09-partiya-va-metallash.md#cr-qrin-009) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QRIN-010](../operations/09-partiya-va-metallash.md#cr-qrin-010) | T1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QRIN-011](../operations/09-partiya-va-metallash.md#cr-qrin-011) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-QRIN-001

**material_taminotchi#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. Other W ga T QR yuboradi, gross 2.5, tare o‘chiq.

**When** tayyorlov_masteri#1 partiyasiz kirimni chop qiladi.

**Then** Fake driver ketma-ketligi print, create:2.500, submit. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#qrin).

Aniq dalil — [`tayyorlov_other_warehouse_receipt_requires_the_qr_print_workflow` · material_receipt.rs:51](../../../src/http/gscale_route_tests/material_receipt.rs#L51). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-QRIN-002

**material_taminotchi#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. Missing W.

**When** tayyorlov_masteri#1 partiyasiz kirimni chop qiladi.

**Then** Printer chaqirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#qrin).

Aniq dalil — [`tayyorlov_other_warehouse_receipt_requires_the_qr_print_workflow` · material_receipt.rs:42](../../../src/http/gscale_route_tests/material_receipt.rs#L42). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-QRIN-003

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. Katalog va ombor mos.

**When** material_taminotchi#1 partiyasiz kirimni chop qiladi.

**Then** Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#qrin).

Aniq dalil — [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-QRIN-004

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. Katalogga mos bo‘lmagan dimensions.

**When** material_taminotchi#1 partiyasiz kirimni chop qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#qrin).

Aniq dalil — [`material_taminotchi_direct_receipt_requires_catalog_dimensions` · material_receipt.rs:320](../../../src/http/gscale_route_tests/material_receipt.rs#L320). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-QRIN-005

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. P yangi QR ni ishlab chiqarishga bog‘lashni boshlaydi. P1 ga kirim ombori, mos guruh va apparat berilgan. Holat available.

**When** material_taminotchi#1 barcode ni nomzodlarda qidiradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Ruxsatli omborda, berilgan guruh va order texnologiyasiga mos bo‘lsa barcode nomzod sifatida ko‘rinadi. Bu o‘qish assignment yaratmaydi. Dastlabki T kvitansiyasi qoladi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/candidates`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-QRIN-006

**tayyorlov_masteri#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. P yangi QR ni ishlab chiqarishga bog‘lashni boshlaydi. P2 ayni guruh va apparatga ega, ammo T1 kirim qilgan ombor P2 doirasida yo‘q.

**When** material_taminotchi#2 barcode ni nomzodlarda qidiradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — P2 nomzodlarida aynan shu barcode ko‘rinmaydi. GET bo‘sh ro‘yxat bilan tugashi mumkin. Yangi assignment va stock harakati yo‘q. P1 mos doirada shu barcode va original receiptni qayta tekshiradi.

**Amal ijrochisi** P2 · **Avval** kirim T1, ombor P2 doirasidan tashqari · **Keyin** asl kirim va ombor saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/candidates`

**Talab asosi** · Q46. Warehouse uchun P2 ning haqiqiy doirasi tekshiriladi. T kvitansiyasi mustaqil vakolat bermaydi. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-QRIN-007

**material_taminotchi#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. Direct GScale chop huquqi yo‘q. I job label uchun boshqa endpoint bor.

**When** aparatchi#1 partiyasiz kirimni chop qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`material_receipt_print_uses_parallel_driver_first_flow` · material_receipt.rs:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) · [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QRIN-008

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. Direct GScale chop huquqi yo‘q. I job label uchun boshqa endpoint bor.

**When** tayyorlov_ishchisi#1 partiyasiz kirimni chop qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`material_receipt_print_uses_parallel_driver_first_flow` · material_receipt.rs:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) · [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QRIN-009

**material_taminotchi#1 → material_taminotchi#2** · P1 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. P1 materialni ombor doirasida tayyorlagan. P2 o‘z hujjati bilan partiyasiz qabul qilmoqchi.

**When** material_taminotchi#2 partiyasiz kirimni chop qiladi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — P2 ning haqiqiy warehouse, katalog va chop ruxsati tekshiriladi. P1 nomiga yozilmaydi. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`material_receipt_print_uses_parallel_driver_first_flow` · material_receipt.rs:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) · [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QRIN-010

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. Qabul qiluvchi tayyorlov ombori va QR printer yo‘li tanlangan.

**When** tayyorlov_masteri#1 partiyasiz kirimni chop qiladi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Batchsiz kirimda ham yangi actor va mavjud manzil tekshiriladi. Bir master ikkinchisining fizik tasdig‘ini meros olmaydi. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`material_receipt_print_uses_parallel_driver_first_flow` · material_receipt.rs:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) · [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QRIN-011

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · NOT_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. Qabul qiluvchi tayyorlov ombori va QR printer yo‘li tanlangan.

**When** tayyorlov_masteri#2 partiyasiz kirimni chop qiladi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Batchsiz kirimda ham yangi actor va mavjud manzil tekshiriladi. Bir master ikkinchisining fizik tasdig‘ini meros olmaydi. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/gscale/material-receipt/print`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#qrin).

Yaqin test — [`material_receipt_print_uses_parallel_driver_first_flow` · material_receipt.rs:55](../../../src/http/gscale_route_tests/material_receipt.rs#L55) · [`material_taminotchi_can_print_material_receipt` · material_receipt.rs:101](../../../src/http/gscale_route_tests/material_receipt.rs#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## METAL

### Metallash, qayta skan va tarix

**Flutter va state** · [`_lookup` · metalayzer_screen.dart:104](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_screen.dart#L104) · [`_complete` · metalayzer_screen.dart:138](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_screen.dart#L138) · [`_load` · metalayzer_materials_screen.dart:82](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_materials_screen.dart#L82) · [`metalayzerScope` · mobile_api_metalayzer.dart:54](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L54) · [`_metalayzerRequest` · mobile_api_metalayzer.dart:106](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L106) · [`allows` · route_access.dart:65](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L65) · [`metalayzerComplete` · mobile_api_metalayzer.dart:66](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L66) · [`metalayzerMaterials` · mobile_api_metalayzer.dart:69](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L69) · [`metalayzerMaterials` · mobile_api_metalayzer.dart:73](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L73)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Router** · [`routes` · core.rs:14](../../../src/http/router/mobile/core.rs#L14) · [`routes` · core.rs:16](../../../src/http/router/mobile/core.rs#L16) · [`routes` · core.rs:15](../../../src/http/router/mobile/core.rs#L15)

**Ruxsat** · Faqat M va metalayzer.access, berilgan ombor. POST da row lock ostida status va kg qayta tekshiriladi.

**ERP, domen va saqlash** · [`mark_raw_material_metalayzer` · postgres_gscale_receipt_store.rs:248](../../../src/db/postgres_gscale_receipt_store.rs#L248) · [`authorize` · metalayzer.rs:25](../../../src/http/handlers/metalayzer.rs#L25) · [`warehouses` · metalayzer.rs:49](../../../src/http/handlers/metalayzer.rs#L49) · [`material` · metalayzer.rs:185](../../../src/http/handlers/metalayzer.rs#L185) · [`complete` · metalayzer.rs:224](../../../src/http/handlers/metalayzer.rs#L224) · [`mark_raw_material_metalayzer` · stock.rs:56](../../../crates/mini_rs_gscale_domain/src/service/stock.rs#L56) · [`materials` · metalayzer.rs:126](../../../src/http/handlers/metalayzer.rs#L126) · [`mark_raw_material_metalayzer` · postgres_gscale_receipt_store.rs:232](../../../src/db/postgres_gscale_receipt_store.rs#L232) · [`SQL · 0197_raw_material_metalayzer` · 0197_raw_material_metalayzer.sql:2](../../../migrations/postgres/0197_raw_material_metalayzer.sql#L2) · [`metalayzer_materials` · postgres_gscale_receipt_store.rs:293](../../../src/db/postgres_gscale_receipt_store.rs#L293)

**Yaqin testlar** · [`metalayzer_accounts_use_the_existing_provisioning_and_login_with_only_their_capability` · metalayzer_role.rs:89](../../../tests/metalayzer_role.rs#L89) · [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:274](../../../tests/metalayzer.rs#L274) · [`test · API rejects another role, missing capability and demo sessions before HTTP` · metalayzer_test.dart:287](../../../../accord_mobile_v2/test/metalayzer_test.dart#L287) · [`test · account changes clear old material and discard late replies` · metalayzer_test.dart:441](../../../../accord_mobile_v2/test/metalayzer_test.dart#L441) · [`postgres_mark_is_atomic_scoped_idempotent_and_retains_other_fields` · metalayzer.rs:386](../../../tests/metalayzer.rs#L386) · [`test · API reads and marks only barcode, then reads persisted true` · metalayzer_test.dart:237](../../../../accord_mobile_v2/test/metalayzer_test.dart#L237) · [`test · rejects stale-account replies, wrong barcode and false completion` · metalayzer_test.dart:266](../../../../accord_mobile_v2/test/metalayzer_test.dart#L266) · [`test · failed mark keeps false and allows an explicit retry` · metalayzer_test.dart:314](../../../../accord_mobile_v2/test/metalayzer_test.dart#L314) · [`marked_material_list_is_scoped_paginated_and_includes_consumed_stock` · metalayzer.rs:203](../../../tests/metalayzer.rs#L203) · [`test · marked materials can be paged, retried and refreshed` · metalayzer_test.dart:99](../../../../accord_mobile_v2/test/metalayzer_test.dart#L99) · [`test · drawer opens the list and switching accounts drops pending pages` · metalayzer_test.dart:167](../../../../accord_mobile_v2/test/metalayzer_test.dart#L167)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · actor, batch, revision, EPC, metallash va kirim qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-METAL-001](../operations/09-partiya-va-metallash.md#cr-metal-001) | M1 → M1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-METAL-002](../operations/09-partiya-va-metallash.md#cr-metal-002) | M1 → M2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METAL-003](../operations/09-partiya-va-metallash.md#cr-metal-003) | M1 → M2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-004](../operations/09-partiya-va-metallash.md#cr-metal-004) | P1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-005](../operations/09-partiya-va-metallash.md#cr-metal-005) | T1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-006](../operations/09-partiya-va-metallash.md#cr-metal-006) | H1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-007](../operations/09-partiya-va-metallash.md#cr-metal-007) | I1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-008](../operations/09-partiya-va-metallash.md#cr-metal-008) | A1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METAL-009](../operations/09-partiya-va-metallash.md#cr-metal-009) | R1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METAL-010](../operations/09-partiya-va-metallash.md#cr-metal-010) | M1 → M1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-METAL-011](../operations/09-partiya-va-metallash.md#cr-metal-011) | M1 → M1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-METAL-012](../operations/09-partiya-va-metallash.md#cr-metal-012) | M1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-METAL-013](../operations/09-partiya-va-metallash.md#cr-metal-013) | M1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-014](../operations/09-partiya-va-metallash.md#cr-metal-014) | M1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METAL-015](../operations/09-partiya-va-metallash.md#cr-metal-015) | M1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-METAL-001

**metalayzer#1 → metalayzer#1** · P1 · COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Reserved, miqdor musbat, ayni M ikki bor.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Asl row ning boshqa maydonlari o‘zgarmaydi. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metal).

Aniq dalil — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:370](../../../tests/metalayzer.rs#L370). [Bajarildi · E08](../test-coverage/runs.md).

#### CR-METAL-002

**metalayzer#1 → metalayzer#2** · P1 · NOT_COVERED · [Q22](../open-questions/README.md#q22)

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Ikkala M ham biriktirilgan. Birinchisi belgiladi.

**When** metalayzer#2 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q22). Tekshiriladigan kod natijasi — Ikkinchi actor uchun owner predicate yo‘q, avvalgi flag bilan success. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M2 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal M2.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q22. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`metalayzer_accounts_use_the_existing_provisioning_and_login_with_only_their_capability` · metalayzer_role.rs:89](../../../tests/metalayzer_role.rs#L89) · [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:274](../../../tests/metalayzer.rs#L274). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METAL-003

**metalayzer#1 → metalayzer#2** · P1 · PARTIALLY_COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. M2 boshqa omborda.

**When** metalayzer#2 skan qilib metallashni tasdiqlaydi.

**Then** Ombor to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M2 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:350](../../../tests/metalayzer.rs#L350).

#### CR-METAL-004

**material_taminotchi#1 → metalayzer#1** · P1 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:366](../../../tests/metalayzer.rs#L366).

#### CR-METAL-005

**tayyorlov_masteri#1 → metalayzer#1** · P1 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:366](../../../tests/metalayzer.rs#L366).

#### CR-METAL-006

**homashyo_rezkachi#1 → metalayzer#1** · P1 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** homashyo_rezkachi#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt H1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:366](../../../tests/metalayzer.rs#L366).

#### CR-METAL-007

**tayyorlov_ishchisi#1 → metalayzer#1** · P1 · PARTIALLY_COVERED · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt I1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q46. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:366](../../../tests/metalayzer.rs#L366).

#### CR-METAL-008

**aparatchi#1 → metalayzer#1** · P1 · NOT_COVERED · [Q22](../open-questions/README.md#q22)

**Given** aparatchi#1 bilan bog‘liq barcode mavjud. Operator ishlatayotgan in_use, musbat kg.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q22). Tekshiriladigan kod natijasi — DB status ro‘yxati in_use ni alohida bloklamaydi. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q22. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:310](../../../tests/metalayzer.rs#L310). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METAL-009

**rezka_master#1 → metalayzer#1** · P1 · NOT_COVERED · [Q22](../open-questions/README.md#q22)

**Given** rezka_master#1 bilan bog‘liq barcode mavjud. Operator ishlatayotgan in_use, musbat kg.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q22). Tekshiriladigan kod natijasi — DB status ro‘yxati in_use ni alohida bloklamaydi. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Ochiq qaror Q22. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:310](../../../tests/metalayzer.rs#L310). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METAL-010

**metalayzer#1 → metalayzer#1** · P1 · COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Consumed, qayta belgilanmoqda.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** 409. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metal).

Aniq dalil — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:358](../../../tests/metalayzer.rs#L358). [Bajarildi · E08](../test-coverage/runs.md).

#### CR-METAL-011

**metalayzer#1 → metalayzer#1** · P1 · COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Metallangan stock keyin consumed bo‘lgan.

**When** metalayzer#1 materials tarixini ochadi.

**Then** Assigned ombordagi eski yozuv ham tarixga kiradi. Read-only. Istemolga qaytarmaydi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metal).

Aniq dalil — [`marked_material_list_is_scoped_paginated_and_includes_consumed_stock` · metalayzer.rs:203](../../../tests/metalayzer.rs#L203). [Bajarildi · E08](../test-coverage/runs.md).

#### CR-METAL-012

**metalayzer#1 → admin#1** · P1 · COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. D POST qilib ko‘rmoqda.

**When** admin#1 skan qilib metallashni tasdiqlaydi.

**Then** Maxsus rol talab etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metal).

Aniq dalil — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:336](../../../tests/metalayzer.rs#L336). [Bajarildi · E08](../test-coverage/runs.md).

#### CR-METAL-013

**metalayzer#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Boshqa rol flagni qo‘ymoqchi.

**When** material_taminotchi#1 skan qilib metallashni tasdiqlaydi.

**Then** Scan va complete M ga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:336](../../../tests/metalayzer.rs#L336).

#### CR-METAL-014

**metalayzer#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Boshqa rol flagni qo‘ymoqchi.

**When** aparatchi#1 skan qilib metallashni tasdiqlaydi.

**Then** Scan va complete M ga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:336](../../../tests/metalayzer.rs#L336).

#### CR-METAL-015

**metalayzer#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Boshqa rol flagni qo‘ymoqchi.

**When** rezka_master#1 skan qilib metallashni tasdiqlaydi.

**Then** Scan va complete M ga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/metalayzer/material` · `POST /v1/mobile/metalayzer/complete` · `GET /v1/mobile/metalayzer/materials`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metal).

Yaqin test — [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:336](../../../tests/metalayzer.rs#L336).
