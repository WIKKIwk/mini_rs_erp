# Material va sarf · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-material) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/material.md) · [Kirish va SQL](../trace/material.md) · [Sinovlar](../coverage/material.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-MATERIAL-001

[BR-MATERIAL-001](../rules/material.md#br-material-001) Start materialini tekshirish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:577`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L577) `raw_material_routes_assign_and_require_scan_for_queue_start` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:216`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L216) `queue_start_commit_failure_does_not_reserve_raw_material_stock` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:494`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L494) `optional_rulon_policy_requires_scan_once_material_is_assigned` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/material_start_receipt.rs:605`](../../../src/http/admin_route_tests/material_start_receipt.rs#L605) `scanned_plan_store_error_preserves_committed_start` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:2278`](../../../src/core/production_map/tests/service_flow.rs#L2278) `raw_material_requirement_group_accepts_alternative_item_group` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:2348`](../../../src/core/production_map/tests/service_flow.rs#L2348) `raw_material_requirement_groups_need_distinct_scanned_materials` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:1622`](../../../src/core/production_map/tests/service_flow.rs#L1622) `raw_material_state_policy_requires_only_staged_scan_before_start` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:213`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L213) `material_scan_input_preserves_legacy_precedence_order_and_duplicates` — o‘tdi [E29](../test-runs.md#e29)
- [`src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs:65`](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L65) `staged_placement_matches_canonical_id_not_display_name` — o‘tdi [E31](../test-runs.md#e31)

**Tayanch natijasi** Kerakli bog‘lanish bo‘lmasa Start 400 oladi. Bog‘langan xomashyoni o‘zgartirish yoki o‘chirish 409 qaytaradi. [`tekshiruv`:766](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L766) · [`tekshiruv`:881](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L881) · [`tekshiruv`:897](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L897) Staged joydagi canonical ID mos, faqat ko‘rinadigan nom mos bo‘lgan ikkinchi kirish rad. [`tekshiruv`:74](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L74) · [`tekshiruv`:78](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L78)

**Given** WIP kirgan laminatsiyada required guruh va bo‘sh barcode

**When** Start

**Then** skip va majburiy guruh ustuvorligi testda ajratiladi

## BR-MATERIAL-002

[BR-MATERIAL-002](../rules/material.md#br-material-002) Material bog‘lash · **VERIFIED** · qisman · parallel holat yo‘q

- [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:5`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) `raw_material_assignment_orders_only_return_active_orders` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:203`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203) `raw_material_assignment_candidates_only_return_assignable_stock` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:1431`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1431) `material_taminotchi_raw_material_assignment_rejects_unassigned_item_group` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:884`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L884) `material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_production_map/materials/rules_tests.rs:4`](../../../src/db/postgres_production_map/materials/rules_tests.rs#L4) `new_assignment_requires_available_unreserved_stock` — o‘tdi [E26](../test-runs.md#e26)
- [`src/db/postgres_production_map/materials/rules_tests.rs:111`](../../../src/db/postgres_production_map/materials/rules_tests.rs#L111) `loaded_assignment_backfills_canonical_id_without_replacing_display_snapshot` — o‘tdi [E26](../test-runs.md#e26)
- [`src/core/production_map/tests/service_flow.rs:718`](../../../src/core/production_map/tests/service_flow.rs#L718) `first_stage_completion_keeps_order_available_for_raw_material_assignment` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/material_assignment_alternatives.rs:113`](../../../src/core/production_map/tests/material_assignment_alternatives.rs#L113) `raw_material_assignment_candidate_options_reuse_the_supplied_map_snapshot` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/tests/service_flow.rs:2187`](../../../src/core/production_map/tests/service_flow.rs#L2187) `raw_material_assignment_returns_choices_and_accepts_selected_apparatus` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Tanlovlar ichidan ko‘rsatilgan laminatsiya apparati assignmentga yoziladi. [`tekshiruv`:2274](../../../src/core/production_map/tests/service_flow.rs#L2274)

**Given** ta’minotchi va master bir barcode ni turli orderga tanladi

**When** parallel POST

**Then** bir barkod faqat bir faol buyurtmaga bog‘lanadi, yutqazgan so‘rov birinchining bog‘lanishini ko‘chirmaydi va yetkazish harakati yozilmaydi

## BR-MATERIAL-003

[BR-MATERIAL-003](../rules/material.md#br-material-003) Rulon eni · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:319`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319) `raw_material_assignment_checks_rulon_size_for_pechat_orders` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:731`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L731) `raw_material_assignment_limits_laminatsiya_roll_width_to_ten_mm_below_and_forty_mm_above_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:360`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L360) `raw_material_assignment_candidates_rank_rulons_by_smallest_leftover` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/dimension_tests.rs:4`](../../../src/http/handlers/admin/production_maps/dimension_tests.rs#L4) `structured_stock_width_wins_over_legacy_item_text` — o‘tdi [E31](../test-runs.md#e31)
- [`src/http/handlers/admin/production_maps/dimension_tests.rs:22`](../../../src/http/handlers/admin/production_maps/dimension_tests.rs#L22) `legacy_stock_still_reads_width_from_text` — o‘tdi [E31](../test-runs.md#e31)
- [`src/http/handlers/admin/production_maps/dimension_tests.rs:32`](../../../src/http/handlers/admin/production_maps/dimension_tests.rs#L32) `tayyorlov_masteri_bypasses_only_the_rulon_width_restriction` — o‘tdi [E31](../test-runs.md#e31)
- [`src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs:4`](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L4) `preparation_roll_is_attached_but_only_cut_children_are_executable` — o‘tdi [E31](../test-runs.md#e31)

**Tayanch natijasi** 985 mm buyurtma uchun 975…1015 mm oraliqdan tashqaridagi 974 va 1016 mm rulonlar mos kelmaydi. [`tekshiruv`:467](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L467) · [`tekshiruv`:486](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L486) · [`tekshiruv`:490](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L490) 1015 mm namunada 1004 tor, 1005 va 1045 mos, 1046 kesishni talab qiladi. En noma’lum bo‘lsa dimensions_missing. [`tekshiruv`:8](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L8) · [`tekshiruv`:9](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L9) · [`tekshiruv`:10](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L10) · [`tekshiruv`:11](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L11) · [`tekshiruv`:12](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L12)

**Given** mos guruh va aktiv bosma apparati, matnida ham en yo‘q uchta rulon, en null, 0 yoki order enidan 31 mm katta

**When** ijro holati hisoblanadi

**Then** birinchi ikkisi dimensions_missing, uchinchisi needs_cutting. Ular tayyor rulon sifatida berilmaydi

## BR-MATERIAL-004

[BR-MATERIAL-004](../rules/material.md#br-material-004) Yetkazishni qabul qilish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/material_start_receipt.rs:151`](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) `active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/material_start_receipt.rs:332`](../../../src/http/admin_route_tests/material_start_receipt.rs#L332) `material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/material_start_receipt.rs:493`](../../../src/http/admin_route_tests/material_start_receipt.rs#L493) `material_start_receipt_rechecks_order_freeze_before_moving_material` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/material_start_receipt.rs:553`](../../../src/http/admin_route_tests/material_start_receipt.rs#L553) `material_start_receipt_rechecks_deliverer_permission_after_selection` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/material_start_receipt.rs:452`](../../../src/http/admin_route_tests/material_start_receipt.rs#L452) `material_start_receipt_rejects_unassigned_operator_and_unassigned_barcode` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Yetkazuvchi va qabul qiluvchi turli ref bilan saqlanadi, keyingi kirimda stock in_use ga o‘tadi. [`tekshiruv`:293](../../../src/http/admin_route_tests/material_start_receipt.rs#L293) · [`tekshiruv`:294](../../../src/http/admin_route_tests/material_start_receipt.rs#L294) · [`tekshiruv`:307](../../../src/http/admin_route_tests/material_start_receipt.rs#L307)

**Given** qabul yozildi va javob yo‘qoldi

**When** yangi actor eski kalitni ishlatadi

**Then** birinchi qabulning ijrochisi va yetkazuvchisi saqlanadi, shu material uchun ikkinchi movement yoki yangi qabul paydo bo‘lmaydi

## BR-MATERIAL-005

[BR-MATERIAL-005](../rules/material.md#br-material-005) Ish vaqtida kirim · **VERIFIED** · qisman · istisno qisman

- [`src/http/admin_route_tests/material_start_receipt.rs:151`](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) `active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/tests/service_flow.rs:1955`](../../../src/core/production_map/tests/service_flow.rs#L1955) `additional_raw_material_is_only_received_by_assigned_worker_while_order_is_active` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Ishlayotgan buyurtmaga qo‘shimcha rulon olinadi. Yakundan so‘ng RawMaterialOrderNotActive qaytadi. [`tekshiruv`:2120](../../../src/core/production_map/tests/service_flow.rs#L2120) · [`tekshiruv`:2180](../../../src/core/production_map/tests/service_flow.rs#L2180)

**Given** paused orderga yangi material qabul qilindi

**When** eski Resume checkpoint qayta yuboriladi

**Then** qabul qilingan yangi material eski checkpoint bilan sessiyadan tushib qolmaydi, yangi intake va uning asl ijrochisi saqlanadi

## BR-MATERIAL-006

[BR-MATERIAL-006](../rules/material.md#br-material-006) Bog‘lash so‘rovi · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/handlers/admin/production_maps/material_link_requests.rs:367`](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L367) `material_link_worker_selection_rejects_empty_duplicate_and_stale_rolls` — o‘tdi [E24](../test-runs.md#e24)
- [`src/db/tests/material_link_requests.rs:70`](../../../src/db/tests/material_link_requests.rs#L70) `material_link_permissions_and_explicit_selection` — DB testi bajarilmadi
- [`test/material_link_request_test.dart:649`](../../../../accord_mobile_v2/test/material_link_request_test.dart#L649) `worker selects requested rolls and admin approves only a subset` — o‘tdi [V03](../test-runs.md#v03)
- [`test/material_link_request_test.dart:830`](../../../../accord_mobile_v2/test/material_link_request_test.dart#L830) `card actions limited to ${entry.role.name}/${entry.ref}` — o‘tdi [V03](../test-runs.md#v03)
- [`src/http/handlers/admin/production_maps/material_link_requests.rs:348`](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L348) `material_link_worker_selection_limits_rolls_and_recipients` — o‘tdi [E26](../test-runs.md#e26)

**Tayanch natijasi** Bo‘sh tanlov va o‘zgargan nomzodlar mos ravishda material_link_selection_required va material_link_candidates_changed beradi. [`tekshiruv`:371](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L371) · [`tekshiruv`:376](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L376)

**Given** pending kartada requester va ta’minotchi

**When** approve bilan cancel birga

**Then** birinchi saqlangan qaror terminal holat bo‘ladi. Approve yutsa faqat tanlangan rulonlar bog‘lanadi, cancel yutsa bog‘lanish yaratilmaydi, keyingi qaror avvalgisini almashtirmaydi

## BR-MATERIAL-007

[BR-MATERIAL-007](../rules/material.md#br-material-007) Ishchi materialni o‘zi tanlashi · **IMPLEMENTED** · qisman · faqat klient

- [`test/worker_material_use_panel_test.dart:50`](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50) `no button without eligible material, permission=$enabled` — o‘tdi [V02](../test-runs.md#v02)
- [`test/worker_material_use_panel_test.dart:71`](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L71) `precomputed material scan: $scenario` — o‘tdi [V02](../test-runs.md#v02)

**Given** bir apparatga ikki aparatchi assigned

**When** bir barcode ikkinchi ref bilan takror

**Then** ikkinchi actor original retry sifatida qabul qilinmaydi

## BR-MATERIAL-008

[BR-MATERIAL-008](../rules/material.md#br-material-008) Qatlam hisoblagichi · **IMPLEMENTED** · qisman · PG bajarilmagan

- [`src/http/admin_route_tests/layer_roll_readings.rs:11`](../../../src/http/admin_route_tests/layer_roll_readings.rs#L11) `mixed_roll_journal_postgres` — ishga tushirilmadi, ignore
- [`test/layer_roll_journal_test.dart:109`](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart#L109) `mount, switch and close PET12 + ${second.$1}${second.$2}` — o‘tdi [V02](../test-runs.md#v02)

**Given** birinchi kuzatuvdan so‘ng boshqa rulon qo‘yildi

**When** kechikkan oldingi mark bir xil va boshqa ref bilan yuboriladi

**Then** original replay va begona conflict ajratiladi

## BR-MATERIAL-009

[BR-MATERIAL-009](../rules/material.md#br-material-009) Apparatning material talabini o‘zgartirish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart:32`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L32) `group save preserves optional canonical material policy` — o‘tdi [V04](../test-runs.md#v04)
- [`test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart:265`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L265) `raw material group picker saves alternative requirement groups` — o‘tdi [V04](../test-runs.md#v04)
- [`test/admin_raw_material_rules_screen_test_cases_resplit_part_02.dart:5`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_02.dart#L5) `required switch does not fake success when backend ignores flag` — o‘tdi [V04](../test-runs.md#v04)
- [`src/core/apparatus_standard/service/tests.rs:225`](../../../src/core/apparatus_standard/service/tests.rs#L225) `worker_material_permission_patch_preserves_other_apparatus_policies` — o‘tdi [E18](../test-runs.md#e18)

**Tayanch natijasi** Mobil mijoz canonical uskuna, expected_revision = 7 va not_required siyosatini so‘rovga joylaydi. [`tekshiruv`:59](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L59)

**Given** qoida ochilgandan keyin queue discipline yangilangan

**When** eski revision va yangi key bilan PUT

**Then** yangi navbat siyosati saqlanadi, patch qabul qilinmaydi

## BR-MATERIAL-010

[BR-MATERIAL-010](../rules/material.md#br-material-010) Material balansi · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`test/admin_raw_material_api_test.dart:1781`](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L1781) `active order raw material intake sends worker contract and parses balance` — o‘tdi [V03](../test-runs.md#v03)
- [`src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs:44`](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L44) `quantity_ledger_preserves_received_consumed_remaining_invariant` — o‘tdi [E31](../test-runs.md#e31)

**Tayanch natijasi** V2 intake javobidan qabul 1000, sarf 0 va qoldiq 1000 ni o‘qidi. [`tekshiruv`:1800](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L1800) · [`tekshiruv`:1801](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L1801) · [`tekshiruv`:1802](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L1802) ERP hisobida (qabul, sarf, qoldiq) available yoki yot orderda (0, 0, 0), o‘z orderida in_use bo‘lsa (1000, 0, 1000), consumed bo‘lsa (1000, 1000, 0). [`tekshiruv`:46](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L46) · [`tekshiruv`:50](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L50) · [`tekshiruv`:54](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L54) · [`tekshiruv`:58](../../../src/http/handlers/admin/production_maps/raw_material_assignment_quantity_tests.rs#L58)

**Given** bitta orderda birliklari “kg”, “ KG ”, “m” va bo‘sh, 2 kg in_use, 3 kg consumed, 9 m boshqa orderga band

**When** ERP assignment javobi V2 tafsilotiga beriladi

**Then** kg uchun 5 qabul, 3 sarf, 2 qoldiq, m uchun nol, bo‘sh birlik qo‘shilmaydi. Stock qayta yozilmaydi

## BR-MATERIAL-011

[BR-MATERIAL-011](../rules/material.md#br-material-011) Materialni orderdan uzish · **CONFLICT** · qisman · parallel holat yo‘q

- [`src/http/admin_route_tests/raw_materials/unlink.rs:4`](../../../src/http/admin_route_tests/raw_materials/unlink.rs#L4) `raw_material_assignment_can_be_unlinked_before_start` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/unlink.rs:115`](../../../src/http/admin_route_tests/raw_materials/unlink.rs#L115) `raw_material_assignment_unlink_rejects_started_stock` — o‘tdi [E04](../test-runs.md#e04)
- [`test/admin_raw_material_api_test.dart:2165`](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2165) `raw material assignment unlink uses backend contract` — o‘tdi [V03](../test-runs.md#v03)
- [`test/admin_raw_material_api_test.dart:2196`](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2196) `raw material assignment unlink explains in-use stock and order` — o‘tdi [V03](../test-runs.md#v03)
- [`test/admin_raw_material_api_test.dart:2233`](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2233) `raw material assignment unlink explains consumed stock and order` — o‘tdi [V03](../test-runs.md#v03)
- [`test/raw_material_assignment_logic_test.dart:90`](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart#L90) `consumption overrides stock status and forbids unlinking` — o‘tdi [V03](../test-runs.md#v03)
- [`test/raw_material_assignment_logic_test.dart:97`](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart#L97) `stock status takes priority, with lookup status as the fallback` — o‘tdi [V03](../test-runs.md#v03)
- [`test/raw_material_assignment_logic_test.dart:111`](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart#L111) `unlinking keeps the roll identity but clears the order association` — o‘tdi [V03](../test-runs.md#v03)
- [`test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart:111`](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart#L111) `scanned assignment shows its order and can be safely unlinked` — o‘tdi [V04](../test-runs.md#v04)
- [`test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart:212`](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart#L212) `scanned ${lockedCase.$1} assignment cannot be unlinked` — o‘tdi [V04](../test-runs.md#v04)
- [`test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart:277`](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart#L277) `assignment screen unlinks expanded raw material assignment` — o‘tdi [V04](../test-runs.md#v04)

**Given** orderga band on_paddon, apparat va guruhga ruxsatli bir foydalanuvchi

**When** V2 da skan va order kartasini ochadi, shu foydalanuvchi DELETE ni ham chaqiradi

**Then** V2 tugmalari bloklangan, ERP mos bog‘lanishni o‘chiradi, bandlik bo‘shaydi, taglikdagi holat saqlanadi. Takrorda bog‘lanish topilmaydi
