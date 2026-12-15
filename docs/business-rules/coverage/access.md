# Rollar va ruxsatlar · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-access) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/access.md) · [Kirish va SQL](../trace/access.md) · [Sinovlar](../coverage/access.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-ACCESS-001

[BR-ACCESS-001](../rules/access.md#br-access-001) Rol huquqini aniqlash · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`tests/metalayzer_role.rs:133`](../../../tests/metalayzer_role.rs#L133) `custom_roles_cannot_give_metalayzer_stock_or_admin_powers` — o‘tdi [E01](../test-runs.md#e01)
- [`src/http/admin_route_tests/brigader_permissions.rs:147`](../../../src/http/admin_route_tests/brigader_permissions.rs#L147) `brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/authz_tests.rs:140`](../../../src/core/authz_tests.rs#L140) `material_taminotchi_system_role_has_raw_material_and_gscale_capabilities` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/authz_tests.rs:124`](../../../src/core/authz_tests.rs#L124) `qolipchi_system_role_has_qolip_capability` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/authz_tests.rs:226`](../../../src/core/authz_tests.rs#L226) `sales_manager_system_role_has_only_sales_planning_and_catalog_capabilities` — o‘tdi [E17](../test-runs.md#e17)

**Tayanch natijasi** Maxsus rol biriktirilsa ham metalayzerga ombor va ma’muriy vakolatlar qo‘shilmaydi. [`tekshiruv`:167](../../../tests/metalayzer_role.rs#L167) · [`tekshiruv`:176](../../../tests/metalayzer_role.rs#L176)

**Given** Rezka masterga admin.access yozilgan

**When** admin roli sahifasini va API ni ochadi

**Then** maxsus roldan tashqari huquq berilmaydi

## BR-ACCESS-002

[BR-ACCESS-002](../rules/access.md#br-access-002) Navbatni ochish · **VERIFIED** · qisman

- **Tayanch** [`test/app_route_capability_test.dart:170`](../../../../accord_mobile_v2/test/app_route_capability_test.dart#L170) `apparatus queue route opens read-only with queue capability` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Navbatni o‘qiy oladigan profil apparat navbatini ochadi, opening WIP boshqaruvini ocholmaydi. [`tekshiruv`:183](../../../../accord_mobile_v2/test/app_route_capability_test.dart#L183) · [`tekshiruv`:186](../../../../accord_mobile_v2/test/app_route_capability_test.dart#L186)

**Given** read bor, manage yo‘q, boshqa grant yo‘q

**When** navbatdan Start POST yuboriladi

**Then** yozuv rad, navbat avvalgidek

## BR-ACCESS-003

[BR-ACCESS-003](../rules/access.md#br-access-003) Brigader ish maydoni · **VERIFIED** · qisman

- [`test/brigader_role_test.dart:77`](../../../../accord_mobile_v2/test/brigader_role_test.dart#L77) `all requested admin components and their nested action routes are open` — o‘tdi [V09](../test-runs.md#v09)
- [`test/brigader_role_test.dart:116`](../../../../accord_mobile_v2/test/brigader_role_test.dart#L116) `omitted administration stays closed even with stale admin grants` — o‘tdi [V09](../test-runs.md#v09)
- **Tayanch** [`src/http/admin_route_tests/brigader_permissions.rs:55`](../../../src/http/admin_route_tests/brigader_permissions.rs#L55) `brigader_reuses_admin_pages_order_creation_and_additional_settings` — o‘tdi [E03](../test-runs.md#e03)
- [`src/http/admin_route_tests/brigader_permissions.rs:147`](../../../src/http/admin_route_tests/brigader_permissions.rs#L147) `brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages` — o‘tdi [E03](../test-runs.md#e03)

**Tayanch natijasi** Brigader tanlangan boshqaruv sahifalarini oladi va with-order so‘rovi 200 qaytaradi. [`tekshiruv`:86](../../../src/http/admin_route_tests/brigader_permissions.rs#L86) · [`tekshiruv`:115](../../../src/http/admin_route_tests/brigader_permissions.rs#L115)

**Given** Brigaderda faqat brigader.access tufayli admin ish maydoni ochiq, boshqa yozish granti yo‘q

**When** grant olib tashlangach eski sahifa xaritani saqlaydi va yangi profil olinadi

**Then** AdminAccess o‘rniga ishlatilgan vakolat endi yetmaydi, xarita revisioni saqlanadi va yangi profil bilan brigader sahifasi ochilmaydi

## BR-ACCESS-004

[BR-ACCESS-004](../rules/access.md#br-access-004) Rezka ish maydoni · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/rezka_master.rs:90`](../../../src/http/admin_route_tests/rezka_master.rs#L90) `rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` — o‘tdi [E03](../test-runs.md#e03)
- [`test/rezka_master_role_test.dart:20`](../../../../accord_mobile_v2/test/rezka_master_role_test.dart#L20) `Rezka master enters the reused operator workspace and scoped settings` — o‘tdi [V01](../test-runs.md#v01)
- [`test/route_access_test.dart:53`](../../../../accord_mobile_v2/test/route_access_test.dart#L53) `brigader and cutting workspaces retain their independent role checks` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Master profili faqat kesish apparati bilan qaytadi, umumiy sozlamalar va rol tayinlovi 403 beradi. [`tekshiruv`:135](../../../src/http/admin_route_tests/rezka_master.rs#L135) · [`tekshiruv`:153](../../../src/http/admin_route_tests/rezka_master.rs#L153)

**Given** eski tokenli master granti olib tashlangan

**When** paddon deep link va GET sequence

**Then** HTTP to‘siladi, UI kesh qarori alohida qayd qilinadi

## BR-ACCESS-005

[BR-ACCESS-005](../rules/access.md#br-access-005) Tayyorlov ishchisi yo‘llari · **VERIFIED** · qisman · rol qisman

- [`test/worker_daily_waste_screen_test.dart:22`](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22) `daily waste for ${role.name}` — o‘tdi [V02](../test-runs.md#v02)
- **Tayanch** [`test/preparation_cutting_work_screen_test.dart:92`](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92) `worker swipes tabs, keeps the warehouse action, and reprints from QR` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** Bichim ishchisining bosh sahifasi o‘z navbati. Oddiy apparat navbati yopiq, kunlik sahifa ochiq. [`tekshiruv`:159](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L159) · [`tekshiruv`:160](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L160) · [`tekshiruv`:161](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L161)

**Given** ishchi profili bor, login false

**When** RouteAccess.allows worker queue va GET queue

**Then** RouteAccess true qaytaradi, tokensiz ERP queue so‘rovi ishchi ma’lumotini qaytarmaydi

## BR-ACCESS-006

[BR-ACCESS-006](../rules/access.md#br-access-006) Savdodan ishlab chiqarishga kirish · **VERIFIED** · qisman · ijobiy usullar qisman

- **Tayanch** [`src/http/router/mobile/sales.rs:136`](../../../src/http/router/mobile/sales.rs#L136) `sales_scope_allows_planning_and_rejects_operational_methods` — o‘tdi [E03](../test-runs.md#e03)
- [`test/route_access_test.dart:32`](../../../../accord_mobile_v2/test/route_access_test.dart#L32) `sales workspace grants cannot bypass the allowed route list` — o‘tdi [V01](../test-runs.md#v01)
- [`src/http/admin_route_tests/sales_permissions.rs:4`](../../../src/http/admin_route_tests/sales_permissions.rs#L4) `sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/admin_route_tests/sales_permissions.rs:268`](../../../src/http/admin_route_tests/sales_permissions.rs#L268) `sales_order_creation_catalog_requests_pass_authorization` — o‘tdi [E24](../test-runs.md#e24)
- [`test/sales_manager_role_test.dart:97`](../../../../accord_mobile_v2/test/sales_manager_role_test.dart#L97) `sales cannot enter operational administration even with stale grants` — o‘tdi [V11](../test-runs.md#v11)

**Tayanch natijasi** Savdo roliga xarita PUT ochiq. Operatsion buyruqlar, jumladan queue-action va move, routerdagi tekshiruvdan o‘tmaydi. [`tekshiruv`:137](../../../src/http/router/mobile/sales.rs#L137) · [`tekshiruv`:155](../../../src/http/router/mobile/sales.rs#L155)

**Given** sales token va bitta order

**When** PUT order-edit, POST lookup va POST queue-action filtrga beriladi

**Then** birinchi ikkitasi true, oxirgisi false

## BR-ACCESS-007

[BR-ACCESS-007](../rules/access.md#br-access-007) Rol va huquq to‘plamini saqlash · **CONFLICT** · qisman · istisno qisman

- [`src/http/admin_route_tests/auth_roles.rs:60`](../../../src/http/admin_route_tests/auth_roles.rs#L60) `admin_capabilities_returns_role_builder_catalog` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/auth_roles.rs:103`](../../../src/http/admin_route_tests/auth_roles.rs#L103) `admin_roles_can_list_system_roles_and_save_custom_packages` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/auth_roles.rs:164`](../../../src/http/admin_route_tests/auth_roles.rs#L164) `admin_roles_hide_legacy_custom_roles_that_conflict_with_system_roles` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/brigader_permissions.rs:147`](../../../src/http/admin_route_tests/brigader_permissions.rs#L147) `brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages` — o‘tdi [E03](../test-runs.md#e03)

**Given** tayyorlov_masteri tizim roli mavjud, test uchun ajratilgan bo‘sh RoleDefinitionStore

**When** admin shu ID va boshqa label bilan yaroqli custom PUT, so‘ng GET qiladi

**Then** normalizer o‘tkazadi, saqlash muvaffaqiyatli bo‘lsa PUT custom obyektni, GET esa faqat tizim ta’rifini qaytaradi

## BR-ACCESS-008

[BR-ACCESS-008](../rules/access.md#br-access-008) Rol, guruh va apparatni tayinlash · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/http/admin_route_tests/auth_roles.rs:382`](../../../src/http/admin_route_tests/auth_roles.rs#L382) `admin_role_assignment_limits_runtime_capabilities` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/auth_roles.rs:465`](../../../src/http/admin_route_tests/auth_roles.rs#L465) `login_returns_effective_capabilities_for_assigned_custom_role` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/brigader_permissions.rs:215`](../../../src/http/admin_route_tests/brigader_permissions.rs#L215) `brigader_user_creation_assigns_staff_system_roles_and_safe_custom_roles` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/authz_tests.rs:192`](../../../src/core/authz_tests.rs#L192) `material_taminotchi_assignment_requires_item_group_scope` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/authz_tests.rs:209`](../../../src/core/authz_tests.rs#L209) `core_system_role_rejects_wrong_principal_role` — o‘tdi [E17](../test-runs.md#e17)
- [`test/admin_aparatchi_assignment_test.dart:6`](../../../../accord_mobile_v2/test/admin_aparatchi_assignment_test.dart#L6) `material apparatus update preserves role and item-group scope` — o‘tdi [V06](../test-runs.md#v06)
- [`src/core/authz_tests.rs:32`](../../../src/core/authz_tests.rs#L32) `aparatchi_system_role_assigns_to_customer_principal` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/authz_tests.rs:67`](../../../src/core/authz_tests.rs#L67) `aparatchi_system_role_assigns_to_aparatchi_principal` — o‘tdi [E17](../test-runs.md#e17)

**Tayanch natijasi** Tayinlangan ruxsat bilan GScale ro‘yxati olinadi, RPS partiya ochishga 403 qaytadi. [`tekshiruv`:442](../../../src/http/admin_route_tests/auth_roles.rs#L442) · [`tekshiruv`:460](../../../src/http/admin_route_tests/auth_roles.rs#L460)

**Given** maxsus Rezka PUT ochiq ish sabab A ni yechishni blokladi

**When** admin xuddi shu ref va apparatga umumiy role-assignments PUT yuboradi

**Then** status, A ning assignmentdagi mavjudligi, ochiq run va live revision oldin va keyin olinadi. Ikkala PUT ga bir xil himoya talab etilishi UNKNOWN

## BR-ACCESS-009

[BR-ACCESS-009](../rules/access.md#br-access-009) Tizim xodimini ro‘yxatga olish · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/core/system_users.rs:306`](../../../src/core/system_users.rs#L306) `brigader_gets_a_unique_native_identity_and_phone_conflicts_are_rejected` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/admin_route_tests/brigader_permissions.rs:4`](../../../src/http/admin_route_tests/brigader_permissions.rs#L4) `brigader_personal_system_user_has_a_93_code_and_logs_in_to_its_own_role` — o‘tdi [E03](../test-runs.md#e03)
- [`tests/metalayzer_role.rs:89`](../../../tests/metalayzer_role.rs#L89) `metalayzer_accounts_use_the_existing_provisioning_and_login_with_only_their_capability` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/metalayzer_role.rs:206`](../../../tests/metalayzer_role.rs#L206) `waste_receiver_is_a_native_system_account_with_only_waste_access` — o‘tdi [E01](../test-runs.md#e01)

**Tayanch natijasi** Ikki brigaderga har xil identifikator beriladi. Bir xil telefonli boshqa yozuv rad etiladi. [`tekshiruv`:323](../../../src/core/system_users.rs#L323) · [`tekshiruv`:338](../../../src/core/system_users.rs#L338)

**Given** xodim eski rol bilan kirgan, tayinlov mavjud

**When** shu ID yangi rolga yangilanib eski token va qayta login orqali profil olinadi

**Then** yangi login joriy rolni olishi, eski tokenning amal qilishi va eski role assignment keyini qayta ishlatishi alohida o‘lchanadi. Eski sessiya talabi UNKNOWN

## BR-ACCESS-010

[BR-ACCESS-010](../rules/access.md#br-access-010) Aparatchi profilini saqlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/workers.rs:12`](../../../src/http/admin_route_tests/workers.rs#L12) `admin_workers_are_separate_from_users_and_persist_level` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:79`](../../../src/http/admin_route_tests/workers.rs#L79) `admin_worker_phone_update_accepts_nine_digit_local_phone` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:113`](../../../src/http/admin_route_tests/workers.rs#L113) `admin_worker_phone_update_returns_duplicate_phone_error` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:820`](../../../src/http/admin_route_tests/workers.rs#L820) `admin_worker_profile_detail_returns_assignments_and_activity` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:944`](../../../src/http/admin_route_tests/workers.rs#L944) `replacement_worker_with_same_name_does_not_inherit_old_history` — o‘tdi [E17](../test-runs.md#e17)
- [`test/admin_worker_detail_screen_test.dart:127`](../../../../accord_mobile_v2/test/admin_worker_detail_screen_test.dart#L127) `worker profile detail resolves exact apparatus ids to names` — o‘tdi [V06](../test-runs.md#v06)

**Tayanch natijasi** Daraja alohida saqlanadi. Ism o‘zgargandan keyin ro‘yxatda yangilangan xodim qaytadi. [`tekshiruv`:41](../../../src/http/admin_route_tests/workers.rs#L41) · [`tekshiruv`:74](../../../src/http/admin_route_tests/workers.rs#L74)

**Given** ism va phone birga, level bo‘sh

**When** PUT workers

**Then** telefonni o‘zgartirish yo‘li tanlanadi. GET dan qaytgan telefon, ism va worker ref oldingisi bilan solishtiriladi, ism tarmog‘i alohida ishga tushmaydi

## BR-ACCESS-011

[BR-ACCESS-011](../rules/access.md#br-access-011) Aparatchini faol ro‘yxatdan chiqarish · **VERIFIED** · qisman · qisman bajarilish xavfi

- **Tayanch** [`src/http/admin_route_tests/workers.rs:161`](../../../src/http/admin_route_tests/workers.rs#L161) `admin_worker_delete_requires_connection_confirmation_and_cleans_assignments` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:269`](../../../src/http/admin_route_tests/workers.rs#L269) `admin_worker_delete_is_blocked_by_active_work_even_when_confirmed` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:334`](../../../src/http/admin_route_tests/workers.rs#L334) `admin_worker_delete_is_blocked_by_open_qolip_checkout` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:944`](../../../src/http/admin_route_tests/workers.rs#L944) `replacement_worker_with_same_name_does_not_inherit_old_history` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/production_map/service_mutation_guard_tests.rs:60`](../../../src/core/production_map/service_mutation_guard_tests.rs#L60) `broad_mutations_exclude_every_scoped_action` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bog‘lanishni tasdiqlamasdan o‘chirish 409, tasdiq bilan 200. Ishchi guruh a’zoligidan ketadi. [`tekshiruv`:217](../../../src/http/admin_route_tests/workers.rs#L217) · [`tekshiruv`:228](../../../src/http/admin_route_tests/workers.rs#L228) · [`tekshiruv`:240](../../../src/http/admin_route_tests/workers.rs#L240)

**Given** sessiyalar bekor qilindi, guruh saqlash xato qaytardi

**When** DELETE javobi va retry

**Then** birinchi chaqiruv xato, bekor qilingan token bilan o‘qish yopiq. Retryda checkout va faol ish qayta tekshiriladi. Yagona rollback kafolati UNKNOWN

## BR-ACCESS-012

[BR-ACCESS-012](../rules/access.md#br-access-012) Ta’minotchi va material guruhini boshqarish · **VERIFIED** · qisman · istisno qisman

- [`src/http/admin_route_tests/auth_roles.rs:199`](../../../src/http/admin_route_tests/auth_roles.rs#L199) `admin_rejects_material_system_role_on_customer_directory_ref` — o‘tdi [E17](../test-runs.md#e17)
- **Tayanch** [`src/core/authz_tests.rs:169`](../../../src/core/authz_tests.rs#L169) `material_taminotchi_assignment_keeps_item_group_scope` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/authz_tests.rs:192`](../../../src/core/authz_tests.rs#L192) `material_taminotchi_assignment_requires_item_group_scope` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:884`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L884) `material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/auth_roles.rs:222`](../../../src/http/admin_route_tests/auth_roles.rs#L222) `admin_creates_material_taminotchi_with_seventy_prefix_code` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/authz_tests.rs:140`](../../../src/core/authz_tests.rs#L140) `material_taminotchi_system_role_has_raw_material_and_gscale_capabilities` — o‘tdi [E17](../test-runs.md#e17)

**Tayanch natijasi** Ta’minotchiga o‘z roli va ikki tanlangan material guruhi saqlanadi. [`tekshiruv`:187](../../../src/core/authz_tests.rs#L187) · [`tekshiruv`:188](../../../src/core/authz_tests.rs#L188)

**Given** custom rol va apparatlari bor ta’minotchi

**When** faqat item-groups PUT

**Then** assignmentda avvalgi apparatlar va yangi guruh saqlanadi. role_id material_taminotchi bo‘ladi. Keyingi profilda aynan qaytgan capability ro‘yxati olinadi

## BR-ACCESS-013

[BR-ACCESS-013](../rules/access.md#br-access-013) Ishlab chiqarish hisobiga kirish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/core/auth/service_tests.rs:38`](../../../src/core/auth/service_tests.rs#L38) `raw_material_split_role_login_is_independent_and_blocked_users_are_denied` — o‘tdi [E21](../test-runs.md#e21)
- [`src/core/auth/service_tests.rs:604`](../../../src/core/auth/service_tests.rs#L604) `aparatchi_login_accepts_worker_phone_and_code` — o‘tdi [E21](../test-runs.md#e21)
- [`src/core/auth/service_tests.rs:856`](../../../src/core/auth/service_tests.rs#L856) `brigader_login_uses_its_numeric_passport_prefix_and_rejects_blocked_or_removed_accounts` — o‘tdi [E21](../test-runs.md#e21)
- [`test/mobile_api_auth_profile_test.dart:24`](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart#L24) `login stores material assigned item groups from response` — o‘tdi [V08](../test-runs.md#v08)
- [`test/app_session_capability_test.dart:19`](../../../../accord_mobile_v2/test/app_session_capability_test.dart#L19) `session profile stores capabilities from login response` — o‘tdi [V08](../test-runs.md#v08)

**Tayanch natijasi** Xomashyo kesuvchisi o‘z ref qiymati bilan kiradi, bloklangach kirishi rad etiladi. [`tekshiruv`:84](../../../src/core/auth/service_tests.rs#L84) · [`tekshiruv`:87](../../../src/core/auth/service_tests.rs#L87)

**Given** tayyorlov ishchisining login ma’lumoti birinchi tekshiruvdan so‘ng o‘zgartirildi

**When** parallel login javob qaytarishga urinadi

**Then** ikkinchi tekshiruv rad va yangi token saqlanmaydi

## BR-ACCESS-014

[BR-ACCESS-014](../rules/access.md#br-access-014) Profil va tayinlovni yangilash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`test/mobile_api_auth_profile_test.dart:55`](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart#L55) `profile refresh replaces material assigned item groups` — o‘tdi [V08](../test-runs.md#v08)
- [`test/app_session_saved_account_test.dart:48`](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L48) `profile refresh updates active account metadata without plaintext` — o‘tdi [V08](../test-runs.md#v08)
- [`test/app_session_saved_account_test.dart:81`](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L81) `failed profile persistence does not mutate the in-memory profile` — o‘tdi [V08](../test-runs.md#v08)
- [`test/app_session_saved_account_test.dart:122`](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L122) `does not load an active account belonging to another endpoint` — o‘tdi [V08](../test-runs.md#v08)

**Tayanch natijasi** Profil qayta o‘qilganda berilgan material guruhlari va omborlar mobil profilga tushadi. [`tekshiruv`:74](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart#L74) · [`tekshiruv`:80](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart#L80)

**Given** apparatlar bir xil qolib faqat material guruhi almashdi

**When** onlyWhenApparatusChanged bilan refresh va keyin oddiy refresh

**Then** birinchi chaqiruv V2 profilini yozmaydi, oddiy refresh esa yangi material guruhini o‘rnatadi

## BR-ACCESS-015

[BR-ACCESS-015](../rules/access.md#br-access-015) Sessiya muddatini va bekor qilinishini tekshirish · **VERIFIED** · qisman · qatlamlararo test yo‘q

- **Tayanch** [`src/core/session/expiry_policy_tests.rs:15`](../../../src/core/session/expiry_policy_tests.rs#L15) `exact_deadline_is_expired_and_optional_ttl_preserves_nonexpiring_sessions` — o‘tdi [E22](../test-runs.md#e22)
- [`src/core/session/expiry_policy_tests.rs:28`](../../../src/core/session/expiry_policy_tests.rs#L28) `restored_sessions_without_expiry_are_removed_across_access_paths` — o‘tdi [E22](../test-runs.md#e22)
- [`src/core/session/expiry_policy_tests.rs:66`](../../../src/core/session/expiry_policy_tests.rs#L66) `expiry_cleanup_preserves_a_newer_record_and_unrelated_json_sessions` — o‘tdi [E22](../test-runs.md#e22)
- [`src/core/admin/service/session_security_tests.rs:69`](../../../src/core/admin/service/session_security_tests.rs#L69) `blocked_account_rejects_cached_token_and_capabilities_without_deadlock` — o‘tdi [E21](../test-runs.md#e21)
- [`src/core/admin/service/session_security_tests.rs:100`](../../../src/core/admin/service/session_security_tests.rs#L100) `blocking_revokes_every_role_and_unblocking_does_not_restore_tokens` — o‘tdi [E21](../test-runs.md#e21)
- [`src/core/admin/service/session_security_tests.rs:142`](../../../src/core/admin/service/session_security_tests.rs#L142) `changing_access_code_revokes_old_tokens` — o‘tdi [E21](../test-runs.md#e21)
- [`src/core/admin/service/session_security_tests.rs:186`](../../../src/core/admin/service/session_security_tests.rs#L186) `unavailable_access_store_fails_closed_for_cached_sessions` — o‘tdi [E21](../test-runs.md#e21)
- [`src/core/session/revocation_tests.rs:63`](../../../src/core/session/revocation_tests.rs#L63) `in_flight_read_cannot_repopulate_cache_after_revocation` — o‘tdi [E30](../test-runs.md#e30)
- [`src/core/session/store_tests.rs:130`](../../../src/core/session/store_tests.rs#L130) `lmdb_updates_and_deletes_expiry_index_entries` — o‘tdi [E30](../test-runs.md#e30)
- [`src/core/session/store_tests.rs:159`](../../../src/core/session/store_tests.rs#L159) `lmdb_deletes_all_sessions_for_exact_principal` — o‘tdi [E30](../test-runs.md#e30)

**Tayanch natijasi** Muddatga bir nanosoniya qolganda sessiya yaroqli, aynan chegarada muddati tugagan. [`tekshiruv`:22](../../../src/core/session/expiry_policy_tests.rs#L22) · [`tekshiruv`:23](../../../src/core/session/expiry_policy_tests.rs#L23)

**Given** foydalanuvchi bloklanishidan avval Start yuborgan, javob kelmagan

**When** token bilan keyingi queue action va yangi login tekshiriladi

**Then** eski token bilan keyingi amal rad. Oldin commit qilingan Start qayta yuborilmaydi, mavjud run va Start event soni o‘lchanadi

## BR-ACCESS-016

[BR-ACCESS-016](../rules/access.md#br-access-016) Hisobdan chiqish · **VERIFIED** · qisman · rol almashuvi qisman

- [`test/app_session_saved_account_test.dart:11`](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L11) `loads the active token from secure saved-account storage` — o‘tdi [V08](../test-runs.md#v08)
- [`src/core/admin/service/session_security_tests.rs:100`](../../../src/core/admin/service/session_security_tests.rs#L100) `blocking_revokes_every_role_and_unblocking_does_not_restore_tokens` — o‘tdi [E21](../test-runs.md#e21)
- **Tayanch** [`test/account_switch_controller_test.dart:149`](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L149) `logout removes only the active profile and clears its session` — o‘tdi [V13](../test-runs.md#v13)
- [`test/account_switch_controller_test.dart:303`](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L303) `logout clears AppSession even when account removal fails` — o‘tdi [V13](../test-runs.md#v13)
- [`src/core/session/store/json.rs:195`](../../../src/core/session/store/json.rs#L195) `independent_json_writers_preserve_renewal_logout_and_unrelated_updates` — o‘tdi [E30](../test-runs.md#e30)

**Tayanch natijasi** Chiqishdan keyin joriy profilning sessiyasi bo‘sh, ikkinchi profil saqlanadi. Server o‘rniga sinov chaqiruvchisi ishlatilgan. [`tekshiruv`:197](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L197) · [`tekshiruv`:200](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L200) · [`tekshiruv`:201](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L201)

**Given** in_progress order bilan tarmoq yo‘q

**When** V2 dan chiqib ayni serverga qayta kiriladi

**Then** saqlangan mahalliy hisob va joriy sessiya tozalanadi. Ishdagi orderga Pause yoki Finish yuborilmaydi. Yetib bormagan logoutdan so‘ng eski tokenning serverdagi yaroqliligi mustaqil o‘lchanadi
