# Xomashyo va inventar harakati · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-stock) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/stock.md) · [Kirish va SQL](../trace/stock.md) · [Sinovlar](../coverage/stock.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-STOCK-001

[BR-STOCK-001](../rules/stock.md#br-stock-001) Inventar va joylarni o‘qish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/inventory_movements.rs:16`](../../../src/http/admin_route_tests/inventory_movements.rs#L16) `preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` — o‘tdi [E16](../test-runs.md#e16)
- [`src/core/inventory_movements_parts/inventory_list_metadata_tests.rs:4`](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4) `inventory_list_metadata_denies_other_roles_and_unknown_repository_state` — o‘tdi [E16](../test-runs.md#e16)
- [`src/core/inventory_movements_parts/inventory_list_metadata_tests.rs:50`](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L50) `inventory_list_metadata_is_opt_in` — o‘tdi [E16](../test-runs.md#e16)
- [`test/inventory_movements_test.dart:182`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L182) `state assets are shared regardless of who placed them` — o‘tdi [V05](../test-runs.md#v05)
- [`src/core/inventory_movements_inline_tests.rs:29`](../../../src/core/inventory_movements_inline_tests.rs#L29) `raw_material_state_placements_return_only_requested_state_assets` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Begona omborni o‘qish va tayyor mahsulotni uzatish 403 beradi. Qabul qilgan omborda xomashyo available bo‘ladi. [`tekshiruv`:77](../../../src/http/admin_route_tests/inventory_movements.rs#L77) · [`tekshiruv`:83](../../../src/http/admin_route_tests/inventory_movements.rs#L83) · [`tekshiruv`:96](../../../src/http/admin_route_tests/inventory_movements.rs#L96)

**Given** tayyorlov masteri so‘rovda finished_goods va warehouse_only false berdi

**When** assets o‘qiladi

**Then** faqat raw_material va ombor filtri ishlaydi

## BR-STOCK-002

[BR-STOCK-002](../rules/stock.md#br-stock-002) Aktivni joylashtirish · **VERIFIED** · qisman · takror qisman

- **Tayanch** [`src/core/inventory_movements_inline_tests.rs:279`](../../../src/core/inventory_movements_inline_tests.rs#L279) `batch_relocation_is_atomic_when_an_asset_is_unavailable` — o‘tdi [E16](../test-runs.md#e16)
- [`src/core/inventory_movements_inline_tests.rs:487`](../../../src/core/inventory_movements_inline_tests.rs#L487) `relocation_cannot_change_custody_warehouse` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/inventory_movements.rs:222`](../../../src/http/admin_route_tests/inventory_movements.rs#L222) `state_relocation_preserves_custody_and_quantity` — o‘tdi [E16](../test-runs.md#e16)
- [`test/inventory_movements_test.dart:164`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L164) `state relocation preserves quantity and custody` — o‘tdi [V05](../test-runs.md#v05)
- [`src/db/tests/inventory_movements.rs:114`](../../../src/db/tests/inventory_movements.rs#L114) `postgres_material_relocations_return_committed_assets_and_replay_safely` — DB testi bajarilmadi

**Tayanch natijasi** Aktivlardan biri mavjud bo‘lmasa AssetUnavailable qaytadi. Birinchi aktiv o‘z joyida va 1-versiyada qoladi. [`tekshiruv`:366](../../../src/core/inventory_movements_inline_tests.rs#L366) · [`tekshiruv`:382](../../../src/core/inventory_movements_inline_tests.rs#L382) · [`tekshiruv`:383](../../../src/core/inventory_movements_inline_tests.rs#L383)

**Given** avvalgi idempotency key, keyingi boshqa joyga ko‘chish ham saqlandi

**When** birinchi kalit qaytarildi

**Then** birinchi javobdagi eski manzil tiklanmaydi, natija oxirgi joyni ko‘rsatadi, qo‘shimcha event, versiya oshishi yoki miqdor siljishi yo‘q

## BR-STOCK-003

[BR-STOCK-003](../rules/stock.md#br-stock-003) Aktivlarni omborga qaytarish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/inventory_movements_inline_tests.rs:387`](../../../src/core/inventory_movements_inline_tests.rs#L387) `batch_return_sends_each_state_asset_to_its_custody_warehouse` — o‘tdi [E16](../test-runs.md#e16)
- [`src/core/inventory_movements_inline_tests.rs:116`](../../../src/core/inventory_movements_inline_tests.rs#L116) `state_relocation_blocks_transfer_until_asset_returns_to_warehouse` — o‘tdi [E16](../test-runs.md#e16)
- [`test/inventory_movements_test.dart:1048`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L1048) `selected state assets return to their own warehouses` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Ikkita aktiv qaytarilganda har biri o‘zining mas’ul omboriga tushadi. [`tekshiruv`:479](../../../src/core/inventory_movements_inline_tests.rs#L479) · [`tekshiruv`:480](../../../src/core/inventory_movements_inline_tests.rs#L480) · [`tekshiruv`:481](../../../src/core/inventory_movements_inline_tests.rs#L481)

**Given** bitta state aktivini ikki odam boshqa kalit bilan qaytaradi

**When** ikkala tx tugadi

**Then** birinchi qaytishdan keyin ikkinchisi state talabini bajarmaydi

## BR-STOCK-004

[BR-STOCK-004](../rules/stock.md#br-stock-004) Omborlararo transfer so‘rash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/inventory_movements_inline_tests.rs:249`](../../../src/core/inventory_movements_inline_tests.rs#L249) `transfer_rejects_same_warehouse_id_case_insensitively` — o‘tdi [E16](../test-runs.md#e16)
- [`src/core/inventory_movements_inline_tests.rs:116`](../../../src/core/inventory_movements_inline_tests.rs#L116) `state_relocation_blocks_transfer_until_asset_returns_to_warehouse` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/inventory_movements.rs:16`](../../../src/http/admin_route_tests/inventory_movements.rs#L16) `preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/inventory_movements.rs:100`](../../../src/http/admin_route_tests/inventory_movements.rs#L100) `assigned_warehouse_users_complete_bilateral_inventory_transfer` — o‘tdi [E16](../test-runs.md#e16)
- [`test/inventory_movements_test.dart:213`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L213) `state-located asset cannot be transferred from a warehouse` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Ombor identifikatorlari faqat harf registri bilan farqlansa SameWarehouse qaytadi. [`tekshiruv`:275](../../../src/core/inventory_movements_inline_tests.rs#L275)

**Given** bitta rulonga turlicha ikki transfer so‘raldi

**When** ikki kalit bilan parallel create

**Then** faqat bitta transfer rulonni band qiladi, ikkinchisida qisman satr qolmaydi

## BR-STOCK-005

[BR-STOCK-005](../rules/stock.md#br-stock-005) Ichki transfer · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/inventory_movements_inline_tests.rs:813`](../../../src/core/inventory_movements_inline_tests.rs#L813) `transfer_between_warehouses_assigned_to_same_actor_completes_immediately` — o‘tdi [E16](../test-runs.md#e16)
- [`test/inventory_movements_test.dart:276`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L276) `transfer between assigned warehouses completes immediately` — o‘tdi [V05](../test-runs.md#v05)
- [`test/inventory_movements_test.dart:313`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L313) `legacy self-transfer completes with one action` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Bir ijrochi ikkala omborga biriktirilganda uzatma darhol Received bo‘ladi, manba bo‘sh qoladi. [`tekshiruv`:866](../../../src/core/inventory_movements_inline_tests.rs#L866) · [`tekshiruv`:881](../../../src/core/inventory_movements_inline_tests.rs#L881)

**Given** admin ikkala omborni ko‘ra oladi, faqat manbaga biriktirilgan

**When** transfer yaratadi

**Then** ichki avtomatik zanjir ishlamaydi, faqat umumiy admin doirasi bilan received, qabulchi qoldig‘i yoki qabul hodisasi yaratilmaydi

## BR-STOCK-006

[BR-STOCK-006](../rules/stock.md#br-stock-006) Transferni tasdiqlash, jo‘natish va olish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/core/inventory_movements_inline_tests.rs:541`](../../../src/core/inventory_movements_inline_tests.rs#L541) `bilateral_transfer_preserves_total_quantity_and_requires_both_sides` — o‘tdi [E16](../test-runs.md#e16)
- [`src/core/inventory_movements_inline_tests.rs:658`](../../../src/core/inventory_movements_inline_tests.rs#L658) `transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/inventory_movements.rs:100`](../../../src/http/admin_route_tests/inventory_movements.rs#L100) `assigned_warehouse_users_complete_bilateral_inventory_transfer` — o‘tdi [E16](../test-runs.md#e16)
- [`src/db/tests/inventory_movements.rs:360`](../../../src/db/tests/inventory_movements.rs#L360) `postgres_inventory_transfer_preserves_six_decimal_quantity_end_to_end` — DB testi bajarilmadi
- [`test/inventory_movements_test.dart:238`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L238) `bilateral transfer reaches received without changing quantity` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Ikki tomonli uzatma Requested dan Received gacha o‘tadi va manzildagi aktiv miqdori 4 bo‘ladi. [`tekshiruv`:598](../../../src/core/inventory_movements_inline_tests.rs#L598) · [`tekshiruv`:640](../../../src/core/inventory_movements_inline_tests.rs#L640) · [`tekshiruv`:653](../../../src/core/inventory_movements_inline_tests.rs#L653)

**Given** ikki qabulchi bir in_transit transfer ochgan

**When** parallel receive, har xil key

**Then** bitta custody almashuvi va har bir aktiv uchun yagona kirim

## BR-STOCK-007

[BR-STOCK-007](../rules/stock.md#br-stock-007) Transferni rad etish yoki bekor qilish · **VERIFIED** · qisman · salbiy holat qisman

- **Tayanch** [`src/core/inventory_movements_inline_tests.rs:900`](../../../src/core/inventory_movements_inline_tests.rs#L900) `rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Rad etilgan aktiv available bo‘ladi, transfer_id tozalanadi va amal kalitining ziddiyati IdempotencyConflict beradi. [`tekshiruv`:981](../../../src/core/inventory_movements_inline_tests.rs#L981) · [`tekshiruv`:982](../../../src/core/inventory_movements_inline_tests.rs#L982) · [`tekshiruv`:996](../../../src/core/inventory_movements_inline_tests.rs#L996)

**Given** approved, jo‘natuvchi ikkita terminalda

**When** cancel va dispatch birga

**Then** faqat bitta holat almashadi, in_transit bo‘lsa rezerv saqlanadi

## BR-STOCK-008

[BR-STOCK-008](../rules/stock.md#br-stock-008) Inventar va ombor o‘zgarishlarini kuzatish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/handlers/admin/system/inventory_live_tests.rs:6`](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L6) `inventory_live_delta_replaces_only_changed_rows_and_backfills_window` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/handlers/admin/system/inventory_live_tests.rs:31`](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L31) `inventory_live_bounds_and_fingerprints_are_scope_and_query_sensitive` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/inventory_live.rs:144`](../../../src/http/admin_route_tests/inventory_live.rs#L144) `inventory_live_material_scope_deltas_resume_and_revocation` — bajarilishi tasdiqlanmadi
- [`test/inventory_view_store_test.dart:245`](../../../../accord_mobile_v2/test/inventory_view_store_test.dart#L245) `committed write cancels stale initial HTTP before publishing` — o‘tdi [V05](../test-runs.md#v05)
- [`test/inventory_view_store_test.dart:324`](../../../../accord_mobile_v2/test/inventory_view_store_test.dart#L324) `authorization reset clears all windows and blocks same-scope reuse` — o‘tdi [V05](../test-runs.md#v05)
- [`test/inventory_live_screen_test.dart:111`](../../../../accord_mobile_v2/test/inventory_live_screen_test.dart#L111) `authorization reset clears visible rows and reports permission` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Delta a ni olib tashlaydi, b va c ni yangilangan tartibda beradi. [`tekshiruv`:10](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L10) · [`tekshiruv`:11](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L11) · [`tekshiruv`:12](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L12)

**Given** limit 500 va 8 ta to‘g‘ri obuna

**When** to‘qqizinchisi qo‘shiladi

**Then** subscription invalid, oldingi sahifa yot hisobga o‘tmaydi

## BR-STOCK-009

[BR-STOCK-009](../rules/stock.md#br-stock-009) Ombor va rulon ro‘yxati · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/warehouses_groups.rs:45`](../../../src/http/admin_route_tests/warehouses_groups.rs#L45) `warehouse_items_are_filtered_searched_and_paginated_on_the_backend` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:905`](../../../src/http/admin_route_tests/warehouses_groups.rs#L905) `material_taminotchi_warehouses_are_limited_to_assigned_warehouses` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:1010`](../../../src/http/admin_route_tests/warehouses_groups.rs#L1010) `werka_without_assignment_gets_an_empty_warehouse_catalog` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:1032`](../../../src/http/admin_route_tests/warehouses_groups.rs#L1032) `material_taminotchi_warehouse_summary_uses_assigned_warehouses_only` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:1067`](../../../src/http/admin_route_tests/warehouses_groups.rs#L1067) `werka_warehouse_summary_and_items_use_assigned_warehouse_scope` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Birinchi sahifada FG-BLACK miqdori 5,5 va qidiruv ham FG-BLACK qaytaradi. [`tekshiruv`:86](../../../src/http/admin_route_tests/warehouses_groups.rs#L86) · [`tekshiruv`:87](../../../src/http/admin_route_tests/warehouses_groups.rs#L87) · [`tekshiruv`:112](../../../src/http/admin_route_tests/warehouses_groups.rs#L112)

**Given** bir xil ko‘rinadigan apparat nomi va haqiqiy ombor, faqat apparatus assignment

**When** shu nom orqali items olinadi

**Then** bir xil ko‘rinadigan nom haqiqiy ombor assignmentini bermaydi, o‘sha omborning items javobi forbidden, mahsulot va qoldiq ochilmaydi

## BR-STOCK-010

[BR-STOCK-010](../rules/stock.md#br-stock-010) Omborni ochish va o‘chirish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/warehouses_groups.rs:573`](../../../src/http/admin_route_tests/warehouses_groups.rs#L573) `admin_can_create_general_warehouse_and_list_it_for_gscale` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:794`](../../../src/http/admin_route_tests/warehouses_groups.rs#L794) `admin_deletes_empty_warehouse_and_its_assignments` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:845`](../../../src/http/admin_route_tests/warehouses_groups.rs#L845) `warehouse_products_require_confirmation_and_active_reservations_block_delete` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Yaratilgan Kalidor umumiy omborlar ro‘yxatiga kiradi, uskuna omborlari orasida ko‘rinmaydi. [`tekshiruv`:588](../../../src/http/admin_route_tests/warehouses_groups.rs#L588) · [`tekshiruv`:601](../../../src/http/admin_route_tests/warehouses_groups.rs#L601) · [`tekshiruv`:619](../../../src/http/admin_route_tests/warehouses_groups.rs#L619)

**Given** sinov bazasida transfer ombor uchun KEY SHARE olgan, omborda bola yoki chiqindi yo‘q

**When** transfer aktiv rezervni avval saqlaydi, delete_products bilan DELETE keyin qulf oladi

**Then** rezerv o‘z kuchida, DELETE rad va ombor, undagi mahsulot hamda assignmentlar saqlanadi

## BR-STOCK-011

[BR-STOCK-011](../rules/stock.md#br-stock-011) Ombor mas’ulini biriktirish va olish · **VERIFIED** · qisman · rollar qisman

- [`src/http/admin_route_tests/warehouses_groups.rs:421`](../../../src/http/admin_route_tests/warehouses_groups.rs#L421) `apparatus_compatibility_scope_survives_display_name_rename` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:500`](../../../src/http/admin_route_tests/warehouses_groups.rs#L500) `legacy_true_warehouse_scope_remains_name_keyed` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:629`](../../../src/http/admin_route_tests/warehouses_groups.rs#L629) `apparatus_assignment_rejects_syntactically_valid_nonexistent_id` — o‘tdi [E16](../test-runs.md#e16)
- **Tayanch** [`src/http/admin_route_tests/warehouses_groups.rs:662`](../../../src/http/admin_route_tests/warehouses_groups.rs#L662) `warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:735`](../../../src/http/admin_route_tests/warehouses_groups.rs#L735) `admin_can_remove_one_warehouse_assignment` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:1219`](../../../src/http/admin_route_tests/warehouses_groups.rs#L1219) `material_taminotchi_sees_only_own_warehouse_assignments` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Sinovdagi brigader biriktiriladi, master va ta’minotchi uchun 400 qaytadi. [`tekshiruv`:698](../../../src/http/admin_route_tests/warehouses_groups.rs#L698) · [`tekshiruv`:712](../../../src/http/admin_route_tests/warehouses_groups.rs#L712) · [`tekshiruv`:727](../../../src/http/admin_route_tests/warehouses_groups.rs#L727)

**Given** worker level Brigader dan oddiyga tushdi

**When** eski apparat va ombor grantini qayta saqlash

**Then** yangi POST oddiy aparatchi uchun rad, yangi assignment yo‘q. UNKNOWN — daraja o‘zgarishi avvalgi grantni ham tozalaydimi. Rol, ref va manzil bo‘yicha avvalgi satrlar soni solishtiriladi

## BR-STOCK-012

[BR-STOCK-012](../rules/stock.md#br-stock-012) Xomashyo qoldig‘i va hodisalarini ko‘rish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:975`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L975) `admin_raw_material_stock_lists_new_stock_model` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1000`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1000) `material_taminotchi_can_list_raw_material_stock_for_assignment` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Xomashyo qoldig‘i ro‘yxatidagi birinchi yozuvda miqdor 12 va holat available. [`tekshiruv`:990](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L990) · [`tekshiruv`:995](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L995) · [`tekshiruv`:996](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L996)

**Given** ombor bir, owner ikkita, actor boshqa

**When** ta’minotchi history o‘qiydi

**Then** berilgan ombor ichida ham faqat owner_role va owner_ref mos voqealar, boshqa egada ayni actor ishlagani uning tarixini ochmaydi

## BR-STOCK-013

[BR-STOCK-013](../rules/stock.md#br-stock-013) Xomashyoni tuzatish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1041`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) `material_taminotchi_can_correct_available_raw_material_without_changing_identity` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Admin 403 oladi, ta’minotchi tahriridan so‘ng GSR-30AA manbasi saqlanadi va qulflangan yozuv 409 beradi. [`tekshiruv`:1082](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1082) · [`tekshiruv`:1102](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1102) · [`tekshiruv`:1116](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1116)

**Given** A omborigagina biriktirilgan ta’minotchi tahrirni ochgan, B ga transferdan keyin rulon yana available va rezervsiz

**When** eski PUT transfer commitidan keyin satr qulfini oladi

**Then** UNKNOWN — B omborida tahrir saqlanadimi. Ikkala javob, stock va GScale miqdori, actor va audit yozuvi qayd etiladi. Muvaffaqiyatsiz tahrirda qisman o‘zgarish bo‘lmasligi solishtiriladi

## BR-STOCK-014

[BR-STOCK-014](../rules/stock.md#br-stock-014) Xomashyoni hisobdan yashirish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1124`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124) `material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` — o‘tdi [E04](../test-runs.md#e04)
- [`test/inventory_movements_test.dart:469`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L469) `available warehouse raw material requires confirmation to delete` — o‘tdi [V05](../test-runs.md#v05)
- [`test/paddon_and_stock_endpoints_test.dart:71`](../../../../accord_mobile_v2/test/paddon_and_stock_endpoints_test.dart#L71) `fallbacks distinguish a delete from a label reprint` — o‘tdi [V09](../test-runs.md#v09)

**Tayanch natijasi** Ruxsatli o‘chirishdan keyin yozuv qidiruvda yo‘q, qulflangan yozuvni o‘chirish 409 beradi. [`tekshiruv`:1179](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1179) · [`tekshiruv`:1182](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1182) · [`tekshiruv`:1202](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1202)

**Given** eski available stockda placement yo‘q, mos ombor

**When** delete va qayta delete

**Then** birinchi marta tarix belgisi qoladi, ikkinchi so‘rov ikkinchi o‘chirish yaratmaydi

## BR-STOCK-015

[BR-STOCK-015](../rules/stock.md#br-stock-015) Xomashyo yorlig‘ini qayta chop etish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1210`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) `admin_reprints_raw_material_without_warehouse_assignment` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1269`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269) `material_taminotchi_reprints_existing_assigned_raw_material_identity` — o‘tdi [E04](../test-runs.md#e04)
- [`test/preparation_production_journal_test.dart:3396`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3396) `production roll QR reprints the existing label (failure: $printFails)` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Admin qayta chopni tasdiqlaydi. Cheklangan tokenlar 403 oladi va saqlangan miqdor 12 bo‘lib qoladi. [`tekshiruv`:1244](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1244) · [`tekshiruv`:1256](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1256) · [`tekshiruv`:1263](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1263)

**Given** prepare o‘tdi, boshqa order rulonni band qildi, ta’minotchi ombor doirasi o‘sha

**When** oldingi kalit bilan confirm beriladi, sinovda audit yozuvi xato qaytaradi

**Then** confirm hamma prepare shartlarini takrorlamaydi. Audit xatosi logga ketadi, yangi stock, receipt yoki ikkinchi rezerv yaratilmaydi

## BR-STOCK-016

[BR-STOCK-016](../rules/stock.md#br-stock-016) Materialga mos orderni topish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:456`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L456) `raw_material_assignment_candidate_orders_only_return_compatible_orders` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/assignment_flow.rs:577`](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L577) `raw_material_routes_assign_and_require_scan_for_queue_start` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:319`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319) `raw_material_assignment_checks_rulon_size_for_pechat_orders` — o‘tdi [E04](../test-runs.md#e04)
- [`test/inventory_movements_test.dart:837`](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L837) `warehouse raw material links only to an eligible order` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Faqat zakaz-compatible va mos bosma uskunasi ko‘rsatiladi, biriktirgandan keyin ro‘yxat bo‘sh. [`tekshiruv`:542](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L542) · [`tekshiruv`:543](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L543) · [`tekshiruv`:570](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L570)

**Given** candidate ko‘rinib turganda boshqa ta’minotchi bog‘ladi

**When** eski tanlovdan yangi assignment

**Then** eski tanlov bilan assignment rad, birinchi saqlangan boshqa order va apparatga bog‘lanish saqlanadi, qayta candidate bo‘sh

## BR-STOCK-017

[BR-STOCK-017](../rules/stock.md#br-stock-017) Kirim QR dan hujjatni topish · **VERIFIED** · qisman · rollar qisman

- [`src/http/stock_entry_route_tests.rs:18`](../../../src/http/stock_entry_route_tests.rs#L18) `stock_entry_lookup_rejects_wrong_method_like_go` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/stock_entry_route_tests.rs:35`](../../../src/http/stock_entry_route_tests.rs#L35) `stock_entry_lookup_requires_barcode_like_go` — o‘tdi [E16](../test-runs.md#e16)
- **Tayanch** [`src/http/stock_entry_route_tests.rs:48`](../../../src/http/stock_entry_route_tests.rs#L48) `stock_entry_lookup_returns_payload_like_go` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/stock_entry_route_tests.rs:69`](../../../src/http/stock_entry_route_tests.rs#L69) `stock_entry_lookup_maps_not_found_and_unavailable_like_go` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Muvaffaqiyatli qidiruv birinchi elementda MAT-STE-001 va line_index 1 qaytaradi. [`tekshiruv`:60](../../../src/http/stock_entry_route_tests.rs#L60) · [`tekshiruv`:64](../../../src/http/stock_entry_route_tests.rs#L64) · [`tekshiruv`:65](../../../src/http/stock_entry_route_tests.rs#L65)

**Given** qabul qilinadigan test sessiyasi, sinov adapterida boshqa omborga tegishli barkod mavjud

**When** barcode bilan lookup handleri chaqiriladi, adapter mos hujjat beradi

**Then** handlerga kelgan natija mustaqil ombor filtrisiz uzatiladi, yangi qabul yozilmaydi. Haqiqiy adapter doirasi va biznes talabi UNKNOWN
